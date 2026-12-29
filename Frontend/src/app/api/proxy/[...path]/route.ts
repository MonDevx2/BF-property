import { NextRequest, NextResponse } from 'next/server';
import { API_INTERNAL_BASE, setAuthCookies, tryRefreshToken } from '@/lib/bff-helpers';

async function forward(req: NextRequest, context: { params: Promise<{ path: string[] }> }) {
  const { path } = await context.params;
  const search = req.nextUrl.search || '';
  const targetUrl = `${API_INTERNAL_BASE}/${path.join('/')}${search}`;
  const method = req.method;
  const hasBody = !['GET', 'HEAD', 'DELETE'].includes(method);
  const contentType = req.headers.get('content-type') || '';

  let rawBody: ArrayBuffer | undefined;
  if (hasBody) {
    rawBody = await req.arrayBuffer();
  }

  const buildHeaders = (token?: string) => {
    const h = new Headers();
    if (contentType) h.set('content-type', contentType);
    if (token) h.set('authorization', `Bearer ${token}`);
    h.set('accept', 'application/json');
    return h;
  };

  let token = req.cookies.get('bf_access_token')?.value;
  let r = await fetch(targetUrl, {
    method,
    headers: buildHeaders(token),
    body: rawBody ? rawBody.slice(0) : undefined,
    cache: 'no-store',
  });

  let refreshed: { access_token: string; refresh_token: string; expires_in: number } | null = null;
  if (r.status === 401) {
    refreshed = await tryRefreshToken(req);
    if (refreshed) {
      token = refreshed.access_token;
      r = await fetch(targetUrl, {
        method,
        headers: buildHeaders(token),
        body: rawBody ? rawBody.slice(0) : undefined,
        cache: 'no-store',
      });
    }
  }

  const respBody = r.status === 204 ? null : await r.arrayBuffer();
  const res = new NextResponse(respBody, {
    status: r.status,
    headers: {
      'content-type': r.headers.get('content-type') || 'application/json',
    },
  });
  if (refreshed) {
    setAuthCookies(res, refreshed.access_token, refreshed.refresh_token, refreshed.expires_in);
  }
  return res;
}

export const GET = forward;
export const POST = forward;
export const PUT = forward;
export const PATCH = forward;
export const DELETE = forward;
