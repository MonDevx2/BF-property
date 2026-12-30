import { NextRequest, NextResponse } from 'next/server';
import { clearAuthCookies, setAuthCookies, tryRefreshToken, verifyCsrfOrigin } from '@/lib/bff-helpers';

export async function POST(req: NextRequest) {
  if (!verifyCsrfOrigin(req)) {
    return NextResponse.json(
      { error: { code: 'CSRF_FORBIDDEN', message: 'Cross-site request blocked' } },
      { status: 403 }
    );
  }
  const refreshed = await tryRefreshToken(req);
  if (!refreshed) {
    const res = NextResponse.json(
      { error: { code: 'UNAUTHORIZED', message: 'Session expired' } },
      { status: 401 }
    );
    clearAuthCookies(res, req);
    return res;
  }
  const res = NextResponse.json({ data: { ok: true } }, { status: 200 });
  setAuthCookies(res, refreshed.access_token, refreshed.refresh_token, refreshed.expires_in, req);
  return res;
}
