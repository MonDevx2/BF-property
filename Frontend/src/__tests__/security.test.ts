import { describe, expect, it } from 'vitest';
import { NextRequest } from 'next/server';
import { resolveImageUrl, safeJsonLd, sanitizeInternalLink } from '@/lib/property-helpers';
import { validateProxyPath, verifyCsrfOrigin } from '@/lib/bff-helpers';

describe('Security helpers', () => {
  it('escapes HTML-breaking characters in JSON-LD output', () => {
    const raw = safeJsonLd({ name: '</script><script>alert(1)</script>&test' });
    expect(raw).not.toContain('</script>');
    expect(raw).toContain('\\u003c/script\\u003e');
    expect(raw).toContain('\\u0026test');
  });

  it('rejects dangerous image URL schemes and traversal paths', () => {
    expect(resolveImageUrl('/uploads/outside/abc-123.jpg')).toBe('/uploads/outside/abc-123.jpg');
    expect(resolveImageUrl('/images/types/condo.jpg')).toBe('/images/types/condo.jpg');
    expect(resolveImageUrl('https://cdn.example.com/a.png')).toBe('https://cdn.example.com/a.png');
    expect(resolveImageUrl('javascript:alert(1)')).toBe('/images/types/singlehouse.jpg');
    expect(resolveImageUrl('data:image/svg+xml,<svg/>')).toBe('/images/types/singlehouse.jpg');
    expect(resolveImageUrl('/uploads//etc/passwd')).toBe('/images/types/singlehouse.jpg');
    expect(resolveImageUrl('/uploads/outside/../seed/house.jpg')).toBe('/images/types/singlehouse.jpg');
    expect(resolveImageUrl('http://evil.example.com/x.jpg')).toBe('/images/types/singlehouse.jpg');
  });

  it('sanitizes internal notification links', () => {
    expect(sanitizeInternalLink('/properties/villa-1')).toBe('/properties/villa-1');
    expect(sanitizeInternalLink('/inquiries')).toBe('/inquiries');
    expect(sanitizeInternalLink('https://evil.com')).toBeNull();
    expect(sanitizeInternalLink('//evil.com')).toBeNull();
    expect(sanitizeInternalLink('javascript:alert(1)')).toBeNull();
    expect(sanitizeInternalLink('/ok\r\nSet-Cookie: evil=1')).toBeNull();
  });

  it('blocks BFF proxy traversal and non-allowlisted prefixes', () => {
    expect(validateProxyPath(['properties', 'villa-1'])).toContain('/api/v1/properties/villa-1');
    expect(validateProxyPath(['admin', 'audit-logs'])).toContain('/api/v1/admin/audit-logs');
    expect(validateProxyPath(['chat', 'ws-ticket'])).toContain('/api/v1/chat/ws-ticket');
    expect(validateProxyPath(['chat', 'rooms'])).toContain('/api/v1/chat/rooms');
    expect(validateProxyPath(['..', 'health'])).toBeNull();
    expect(validateProxyPath(['properties', '..'])).toBeNull();
    expect(validateProxyPath(['unknown', 'route'])).toBeNull();
    expect(validateProxyPath(['properties', 'a%2fb'])).toBeNull();
    expect(validateProxyPath([])).toBeNull();
  });

  it('blocks cross-site CSRF requests on state-changing methods', () => {
    const crossOrigin = new NextRequest('http://localhost:3000/api/auth/login', {
      method: 'POST',
      headers: { host: 'localhost:3000', origin: 'https://evil.example' },
    });
    expect(verifyCsrfOrigin(crossOrigin)).toBe(false);

    const crossSiteFetch = new NextRequest('http://localhost:3000/api/proxy/properties', {
      method: 'POST',
      headers: { host: 'localhost:3000', 'sec-fetch-site': 'cross-site' },
    });
    expect(verifyCsrfOrigin(crossSiteFetch)).toBe(false);

    const sameOrigin = new NextRequest('http://localhost:3000/api/auth/login', {
      method: 'POST',
      headers: { host: 'localhost:3000', origin: 'http://localhost:3000' },
    });
    expect(verifyCsrfOrigin(sameOrigin)).toBe(true);

    const safeGet = new NextRequest('http://localhost:3000/api/proxy/properties', {
      method: 'GET',
      headers: { host: 'localhost:3000', origin: 'https://evil.example' },
    });
    expect(verifyCsrfOrigin(safeGet)).toBe(true);
  });
});
