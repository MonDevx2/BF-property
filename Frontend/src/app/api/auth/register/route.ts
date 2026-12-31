import { NextRequest, NextResponse } from 'next/server';
import { clientIpHeaders } from '@/lib/client-ip';
import { API_INTERNAL_BASE, setAuthCookies, verifyCsrfOrigin } from '@/lib/bff-helpers';

export async function POST(req: NextRequest) {
  if (!verifyCsrfOrigin(req)) {
    return NextResponse.json(
      { error: { code: 'CSRF_FORBIDDEN', message: 'Cross-site request blocked' } },
      { status: 403 }
    );
  }
  const body = await req.json().catch(() => null);
  const r = await fetch(`${API_INTERNAL_BASE}/auth/register`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json', ...clientIpHeaders(req.headers) },
    body: JSON.stringify(body),
    cache: 'no-store',
  });
  const data = await r.json().catch(() => ({ error: { code: 'BAD_RESPONSE', message: 'Invalid server response' } }));
  if (!r.ok) {
    return NextResponse.json(data, { status: r.status });
  }
  const res = NextResponse.json({ data: { user: data.data.user } }, { status: 201 });
  setAuthCookies(res, data.data.access_token, data.data.refresh_token, data.data.expires_in, req);
  return res;
}
