import { NextRequest, NextResponse } from 'next/server';
import { clientIpHeaders } from '@/lib/client-ip';
import {
  setAuthCookies,
  tryRefreshToken,
  validateProxyPath,
  verifyCsrfOrigin,
} from '@/lib/bff-helpers';

const MAX_UPLOAD_BODY = 26 * 1024 * 1024;
const MAX_JSON_BODY = 2 * 1024 * 1024;

function isUploadPath(segments: string[]): boolean {
  return (
    segments[0] === 'uploads' ||
    (segments[0] === 'users' && segments[1] === 'me' && segments[2] === 'avatar') ||
    (segments[0] === 'hotel-bookings' && segments[2] === 'slips')
  );
}

async function forward(req: NextRequest, context: { params: Promise<{ path: string[] }> }) {
  if (!verifyCsrfOrigin(req)) {
    return NextResponse.json(
      { error: { code: 'CSRF_FORBIDDEN', message: 'Cross-site request blocked' } },
      { status: 403 }
    );
  }

  const { path } = await context.params;
  const baseTarget = validateProxyPath(path);
  if (!baseTarget) {
    return NextResponse.json(
      { error: { code: 'INVALID_PATH', message: 'Invalid API proxy path' } },
      { status: 400 }
    );
  }

  const search = req.nextUrl.search || '';
  const targetUrl = `${baseTarget}${search}`;
  const method = req.method;
  const hasBody = !['GET', 'HEAD', 'DELETE'].includes(method);
  const contentType = (req.headers.get('content-type') || '').toLowerCase();
  const uploadRoute = isUploadPath(path);
  const maxBytes = uploadRoute ? MAX_UPLOAD_BODY : MAX_JSON_BODY;

  const contentLength = Number(req.headers.get('content-length') || '0');
  if (Number.isFinite(contentLength) && contentLength > maxBytes) {
    return NextResponse.json(
      { error: { code: 'PAYLOAD_TOO_LARGE', message: 'Request body exceeds allowed size' } },
      { status: 413 }
    );
  }

  let rawBody: ArrayBuffer | undefined;
  if (hasBody) {
    rawBody = await req.arrayBuffer();
    if (rawBody.byteLength > maxBytes) {
      return NextResponse.json(
        { error: { code: 'PAYLOAD_TOO_LARGE', message: 'Request body exceeds allowed size' } },
        { status: 413 }
      );
    }
    if (rawBody.byteLength > 0) {
      const validType = uploadRoute
        ? contentType.startsWith('multipart/form-data') || contentType.startsWith('application/json')
        : contentType.startsWith('application/json');
      if (!validType) {
        return NextResponse.json(
          { error: { code: 'UNSUPPORTED_MEDIA_TYPE', message: 'Unsupported Content-Type' } },
          { status: 415 }
        );
      }
    }
  }

  const buildHeaders = (token?: string) => {
    const h = new Headers(clientIpHeaders(req.headers));
    const rawCt = req.headers.get('content-type');
    if (rawCt && hasBody) h.set('content-type', rawCt);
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
  const respHeaders: Record<string, string> = {
    'content-type': r.headers.get('content-type') || 'application/json',
    'cache-control': 'no-store',
    'x-content-type-options': 'nosniff',
  };
  const disposition = r.headers.get('content-disposition');
  if (disposition) {
    respHeaders['content-disposition'] = disposition;
  }
  const res = new NextResponse(respBody, {
    status: r.status,
    headers: respHeaders,
  });
  if (refreshed) {
    setAuthCookies(res, refreshed.access_token, refreshed.refresh_token, refreshed.expires_in, req);
  }
  return res;
}

export const GET = forward;
export const POST = forward;
export const PUT = forward;
export const PATCH = forward;
export const DELETE = forward;
