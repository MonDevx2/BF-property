import { NextRequest, NextResponse } from 'next/server';
import { clientIpHeaders } from './client-ip';

export const API_INTERNAL_BASE = (
  process.env.API_INTERNAL_URL || 'http://localhost:8080/api/v1'
).replace(/\/$/, '');

export const ALLOWED_PROXY_PREFIXES = new Set([
  'properties',
  'users',
  'favorites',
  'inquiries',
  'chat',
  'saved-searches',
  'notifications',
  'uploads',
  'subscriptions',
  'reference',
  'admin',
  'auth',
  'system',
  'agents',
  'crm',
  'agency',
  'role-applications',
  'hotels',
  'hotel-bookings',
  'boost-orders',
]);

export function validateProxyPath(segments: string[]): string | null {
  if (!Array.isArray(segments) || segments.length === 0 || segments.length > 8) {
    return null;
  }
  if (!ALLOWED_PROXY_PREFIXES.has(segments[0])) {
    return null;
  }
  for (const seg of segments) {
    if (
      !seg ||
      seg === '.' ||
      seg === '..' ||
      seg.length > 160 ||
      /[/\\%?#@\s\x00-\x1f]/.test(seg) ||
      seg.includes('://')
    ) {
      return null;
    }
  }
  try {
    const base = new URL(API_INTERNAL_BASE);
    const resolved = new URL(`${API_INTERNAL_BASE}/${segments.join('/')}`);
    if (resolved.origin !== base.origin || !resolved.pathname.startsWith('/api/v1/')) {
      return null;
    }
    return resolved.toString();
  } catch {
    return null;
  }
}

export function verifyCsrfOrigin(req: NextRequest): boolean {
  const method = req.method.toUpperCase();
  if (method === 'GET' || method === 'HEAD' || method === 'OPTIONS') {
    return true;
  }
  if (req.headers.get('sec-fetch-site')?.toLowerCase() === 'cross-site') {
    return false;
  }
  const reqHost = (
    req.headers.get('x-forwarded-host') ||
    req.headers.get('host') ||
    req.nextUrl.host
  )
    .split(',')[0]
    .trim()
    .toLowerCase();

  const origin = req.headers.get('origin');
  if (origin) {
    try {
      return new URL(origin).host.toLowerCase() === reqHost;
    } catch {
      return false;
    }
  }
  const referer = req.headers.get('referer');
  if (referer) {
    try {
      return new URL(referer).host.toLowerCase() === reqHost;
    } catch {
      return false;
    }
  }
  return true;
}

export function isSecureRequest(req?: NextRequest): boolean {
  if (process.env.COOKIE_SECURE === 'true') return true;
  if (!req) return false;
  if (req.headers.get('x-forwarded-proto')?.split(',')[0].trim().toLowerCase() === 'https') {
    return true;
  }
  return req.nextUrl.protocol === 'https:';
}

function cookieBase(req?: NextRequest) {
  return {
    httpOnly: true,
    sameSite: 'lax' as const,
    secure: isSecureRequest(req),
    path: '/',
  };
}

export function setAuthCookies(
  res: NextResponse,
  accessToken: string,
  refreshToken: string,
  expiresIn = 3600,
  req?: NextRequest
) {
  const base = cookieBase(req);
  res.cookies.set('bf_access_token', accessToken, {
    ...base,
    maxAge: expiresIn,
  });
  res.cookies.set('bf_refresh_token', refreshToken, {
    ...base,
    maxAge: 60 * 60 * 24 * 30,
  });
}

export function clearAuthCookies(res: NextResponse, req?: NextRequest) {
  const base = cookieBase(req);
  res.cookies.set('bf_access_token', '', { ...base, maxAge: 0 });
  res.cookies.set('bf_refresh_token', '', { ...base, maxAge: 0 });
}

export async function tryRefreshToken(req: NextRequest): Promise<{
  access_token: string;
  refresh_token: string;
  expires_in: number;
} | null> {
  const refreshToken = req.cookies.get('bf_refresh_token')?.value;
  if (!refreshToken) return null;
  try {
    const r = await fetch(`${API_INTERNAL_BASE}/auth/refresh`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json', ...clientIpHeaders(req.headers) },
      body: JSON.stringify({ refresh_token: refreshToken }),
      cache: 'no-store',
    });
    if (!r.ok) return null;
    const json = await r.json();
    if (!json?.data?.access_token) return null;
    return json.data;
  } catch {
    return null;
  }
}
