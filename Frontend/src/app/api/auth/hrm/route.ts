import { randomBytes } from 'node:crypto';
import { NextRequest, NextResponse } from 'next/server';
import { API_INTERNAL_BASE, isSecureRequest, setAuthCookies, verifyCsrfOrigin } from '@/lib/bff-helpers';
import { clientIpHeaders } from '@/lib/client-ip';

const STATE_COOKIE = 'bf_hrm_state';

function stateCookie(req: NextRequest, maxAge: number) {
  return { httpOnly: true, sameSite: 'lax' as const, secure: isSecureRequest(req), path: '/api/auth/hrm', maxAge };
}

/** Starts a staff sign-in: BF-HRM asks for the password, so it never reaches this site. */
export async function GET(req: NextRequest) {
  const hrm = process.env.HRM_WEB_URL?.replace(/\/+$/, '');
  if (!hrm) return new NextResponse('Not found', { status: 404 });
  const state = randomBytes(24).toString('base64url');
  const res = NextResponse.redirect(`${hrm}/connect/bfproperty?state=${state}`);
  res.cookies.set(STATE_COOKIE, state, stateCookie(req, 600));
  return res;
}

/** Trades the ticket from BF-HRM for a session. */
export async function POST(req: NextRequest) {
  const refuse = (status: number, code: string) =>
    NextResponse.json({ error: { code, message: 'Sign-in refused' } }, { status });
  if (!verifyCsrfOrigin(req)) return refuse(403, 'CSRF_FORBIDDEN');
  const body = await req.json().catch(() => null);
  const state = req.cookies.get(STATE_COOKIE)?.value;
  // Without this, a made-up link could sign a visitor in to somebody else's account
  if (!state || typeof body?.ticket !== 'string' || body.state !== state) return refuse(401, 'STATE_MISMATCH');

  const r = await fetch(`${API_INTERNAL_BASE}/auth/hrm`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json', ...clientIpHeaders(req.headers) },
    body: JSON.stringify({ ticket: body.ticket }),
    cache: 'no-store',
  }).catch(() => null);
  const data = await r?.json().catch(() => null);
  const res =
    r?.ok && data?.data
      ? NextResponse.json({ data: { user: data.data.user } })
      : refuse(r?.status ?? 503, data?.error?.code ?? 'UNAVAILABLE');
  if (r?.ok && data?.data) {
    setAuthCookies(res, data.data.access_token, data.data.refresh_token, data.data.expires_in, req);
  }
  res.cookies.set(STATE_COOKIE, '', stateCookie(req, 0));
  return res;
}
