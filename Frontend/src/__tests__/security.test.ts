import { clientIpHeaders } from '@/lib/client-ip';
import { describe, expect, it, vi } from 'vitest';
import { NextRequest } from 'next/server';
import {
  getSafeTourEmbedUrl,
  resolveImageUrl,
  safeJsonLd,
  sanitizeInternalLink,
} from '@/lib/property-helpers';
import { buildSocialShareUrls, isValidShareUrl } from '@/lib/social-share';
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
    expect(resolveImageUrl('/uploads/chat/floorplan-1.png')).toBe('/uploads/chat/floorplan-1.png');
    expect(resolveImageUrl('/images/types/condo.jpg')).toBe('/images/types/condo.jpg');
    expect(resolveImageUrl('https://cdn.example.com/a.png')).toBe('https://cdn.example.com/a.png');
    expect(resolveImageUrl('javascript:alert(1)')).toBe('/images/types/singlehouse.jpg');
    expect(resolveImageUrl('data:image/svg+xml,<svg/>')).toBe('/images/types/singlehouse.jpg');
    expect(resolveImageUrl('/uploads//etc/passwd')).toBe('/images/types/singlehouse.jpg');
    expect(resolveImageUrl('/uploads/outside/../seed/house.jpg')).toBe('/images/types/singlehouse.jpg');
    expect(resolveImageUrl('http://evil.example.com/x.jpg')).toBe('/images/types/singlehouse.jpg');
  });

  it('sanitizes 360 virtual tour and video embed URLs against XSS/untrusted hosts', () => {
    expect(getSafeTourEmbedUrl('https://www.youtube.com/watch?v=dQw4w9WgXcQ')).toBe(
      'https://www.youtube-nocookie.com/embed/dQw4w9WgXcQ'
    );
    expect(getSafeTourEmbedUrl('https://youtu.be/dQw4w9WgXcQ')).toBe(
      'https://www.youtube-nocookie.com/embed/dQw4w9WgXcQ'
    );
    expect(getSafeTourEmbedUrl('https://vimeo.com/123456789')).toBe(
      'https://player.vimeo.com/video/123456789'
    );
    expect(getSafeTourEmbedUrl('https://my.matterport.com/show/?m=abc123')).toBe(
      'https://my.matterport.com/show/?m=abc123'
    );
    expect(getSafeTourEmbedUrl('https://kuula.co/share/collection/7kabc')).toBe(
      'https://kuula.co/share/collection/7kabc'
    );
    expect(getSafeTourEmbedUrl('javascript:alert(1)')).toBeNull();
    expect(getSafeTourEmbedUrl('http://www.youtube.com/watch?v=dQw4w9WgXcQ')).toBeNull();
    expect(getSafeTourEmbedUrl('https://evil.example.com/embed/123')).toBeNull();
    expect(getSafeTourEmbedUrl('https://user:pass@my.matterport.com/show/?m=1')).toBeNull();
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
    expect(validateProxyPath(['agents'])).toContain('/api/v1/agents');
    expect(validateProxyPath(['crm', 'leads'])).toContain('/api/v1/crm/leads');
    expect(validateProxyPath(['crm', 'calendar.ics'])).toContain('/api/v1/crm/calendar.ics');
    expect(validateProxyPath(['agency', 'leads'])).toContain('/api/v1/agency/leads');
    expect(validateProxyPath(['role-applications'])).toContain('/api/v1/role-applications');
    expect(validateProxyPath(['crm', '..'])).toBeNull();
    expect(validateProxyPath(['..', 'health'])).toBeNull();
    expect(validateProxyPath(['properties', '..'])).toBeNull();
    expect(validateProxyPath(['unknown', 'route'])).toBeNull();
    expect(validateProxyPath(['properties', 'a%2fb'])).toBeNull();
    expect(validateProxyPath([])).toBeNull();
  });

  it('builds encoded HTTPS social share URLs and rejects unsafe schemes', () => {
    expect(isValidShareUrl('https://bf-property.example/properties/villa-1')).toBe(true);
    expect(isValidShareUrl('http://localhost:3000/properties/villa-1')).toBe(true);
    expect(isValidShareUrl('javascript:alert(1)')).toBe(false);
    expect(isValidShareUrl('data:text/html,<script>alert(1)</script>')).toBe(false);
    expect(
      buildSocialShareUrls({ url: 'javascript:alert(1)', title: 'Bad', caption: 'Bad' })
    ).toBeNull();

    const targets = buildSocialShareUrls({
      url: 'https://bf-property.example/properties/grand-villa?ref=social',
      title: 'Grand Villa Bangkok',
      caption: 'Check out Grand Villa Bangkok',
      hashtags: ['#BFproperty', 'Bangkok'],
    });
    expect(targets).not.toBeNull();
    expect(new URL(targets!.facebook).origin).toBe('https://www.facebook.com');
    expect(new URL(targets!.line).origin).toBe('https://social-plugins.line.me');
    expect(new URL(targets!.x).origin).toBe('https://twitter.com');
    expect(new URL(targets!.whatsapp).origin).toBe('https://wa.me');
    expect(new URL(targets!.telegram).origin).toBe('https://t.me');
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

  it('reports the visitor address only when the shared secret is set', () => {
    const incoming = new Headers({ 'x-forwarded-for': '1.1.1.1, 203.0.113.7' });
    vi.stubEnv('WEB_PROXY_SECRET', '');
    expect(clientIpHeaders(incoming)).toEqual({});
    vi.stubEnv('WEB_PROXY_SECRET', 's3cret');
    expect(clientIpHeaders(incoming)).toEqual({
      'x-bff-client-ip': '203.0.113.7',
      'x-bff-secret': 's3cret',
    });
    expect(clientIpHeaders(new Headers())).toEqual({});
    vi.unstubAllEnvs();
  });
});
