import { NextRequest, NextResponse } from 'next/server';
import { clientIpHeaders } from '@/lib/client-ip';
import { API_INTERNAL_BASE, clearAuthCookies, verifyCsrfOrigin } from '@/lib/bff-helpers';

export async function POST(req: NextRequest) {
  if (!verifyCsrfOrigin(req)) {
    return NextResponse.json(
      { error: { code: 'CSRF_FORBIDDEN', message: 'Cross-site request blocked' } },
      { status: 403 }
    );
  }
  const accessToken = req.cookies.get('bf_access_token')?.value;
  const refreshToken = req.cookies.get('bf_refresh_token')?.value;
  if (accessToken || refreshToken) {
    const headers: Record<string, string> = {
      'Content-Type': 'application/json',
      ...clientIpHeaders(req.headers),
    };
    if (accessToken) headers.Authorization = `Bearer ${accessToken}`;
    await fetch(`${API_INTERNAL_BASE}/auth/logout`, {
      method: 'POST',
      headers,
      body: JSON.stringify({ refresh_token: refreshToken }),
      cache: 'no-store',
    }).catch(() => undefined);
  }
  const res = NextResponse.json({ data: { ok: true } }, { status: 200 });
  clearAuthCookies(res, req);
  return res;
}
