import { NextRequest, NextResponse } from 'next/server';
import { clientIpHeaders } from '@/lib/client-ip';
import { API_INTERNAL_BASE, setAuthCookies, tryRefreshToken } from '@/lib/bff-helpers';

export async function GET(req: NextRequest) {
  let token = req.cookies.get('bf_access_token')?.value;
  let refreshed: { access_token: string; refresh_token: string; expires_in: number } | null = null;

  if (!token) {
    refreshed = await tryRefreshToken(req);
    token = refreshed?.access_token;
  }
  if (!token) {
    return NextResponse.json({ data: null }, { status: 200 });
  }

  let r = await fetch(`${API_INTERNAL_BASE}/users/me`, {
    headers: { Authorization: `Bearer ${token}`, ...clientIpHeaders(req.headers) },
    cache: 'no-store',
  });

  if (r.status === 401 && !refreshed) {
    refreshed = await tryRefreshToken(req);
    if (refreshed) {
      r = await fetch(`${API_INTERNAL_BASE}/users/me`, {
        headers: {
          Authorization: `Bearer ${refreshed.access_token}`,
          ...clientIpHeaders(req.headers),
        },
        cache: 'no-store',
      });
    }
  }

  if (!r.ok) {
    return NextResponse.json({ data: null }, { status: 200 });
  }
  const data = await r.json();
  const res = NextResponse.json(data, { status: 200 });
  if (refreshed) {
    setAuthCookies(res, refreshed.access_token, refreshed.refresh_token, refreshed.expires_in, req);
  }
  return res;
}
