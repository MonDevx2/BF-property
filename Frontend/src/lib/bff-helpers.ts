import { NextRequest, NextResponse } from 'next/server';

export const API_INTERNAL_BASE = (
  process.env.API_INTERNAL_URL || 'http://localhost:8080/api/v1'
).replace(/\/$/, '');

const COOKIE_BASE = {
  httpOnly: true,
  sameSite: 'lax' as const,
  secure: process.env.COOKIE_SECURE === 'true',
  path: '/',
};

export function setAuthCookies(
  res: NextResponse,
  accessToken: string,
  refreshToken: string,
  expiresIn = 3600
) {
  res.cookies.set('bf_access_token', accessToken, {
    ...COOKIE_BASE,
    maxAge: expiresIn,
  });
  res.cookies.set('bf_refresh_token', refreshToken, {
    ...COOKIE_BASE,
    maxAge: 60 * 60 * 24 * 30,
  });
}

export function clearAuthCookies(res: NextResponse) {
  res.cookies.set('bf_access_token', '', { ...COOKIE_BASE, maxAge: 0 });
  res.cookies.set('bf_refresh_token', '', { ...COOKIE_BASE, maxAge: 0 });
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
      headers: { 'Content-Type': 'application/json' },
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
