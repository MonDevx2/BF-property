import { NextRequest, NextResponse } from 'next/server';
import { clearAuthCookies, setAuthCookies, tryRefreshToken } from '@/lib/bff-helpers';

export async function POST(req: NextRequest) {
  const refreshed = await tryRefreshToken(req);
  if (!refreshed) {
    const res = NextResponse.json(
      { error: { code: 'UNAUTHORIZED', message: 'Session expired' } },
      { status: 401 }
    );
    clearAuthCookies(res);
    return res;
  }
  const res = NextResponse.json({ data: { ok: true } }, { status: 200 });
  setAuthCookies(res, refreshed.access_token, refreshed.refresh_token, refreshed.expires_in);
  return res;
}
