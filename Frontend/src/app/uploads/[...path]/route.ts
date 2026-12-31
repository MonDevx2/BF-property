import { NextRequest, NextResponse } from 'next/server';
import { API_INTERNAL_BASE } from '@/lib/bff-helpers';

export const dynamic = 'force-dynamic';

// The API stores photos in one folder per kind. Anything else is not a photo of ours.
const FOLDERS = /^(outside|inside|avatars|seed|chat)$/;
const FILE_NAME = /^[a-zA-Z0-9][a-zA-Z0-9._-]{0,200}$/;
const PASS_ON = ['content-type', 'content-length', 'content-range', 'accept-ranges', 'last-modified', 'etag'];

/**
 * Photos come from the API. This is a route and not a rewrite, because a rewrite keeps the
 * address it was built with, and the API's address is only known where the server runs.
 */
export async function GET(req: NextRequest, context: { params: Promise<{ path: string[] }> }) {
  const { path } = await context.params;
  if (path.length !== 2 || !FOLDERS.test(path[0]) || !FILE_NAME.test(path[1])) {
    return new NextResponse(null, { status: 404 });
  }

  const ask = new Headers();
  for (const name of ['range', 'if-none-match', 'if-modified-since']) {
    const value = req.headers.get(name);
    if (value) ask.set(name, value);
  }

  let photo: Response;
  try {
    photo = await fetch(`${new URL(API_INTERNAL_BASE).origin}/uploads/${path[0]}/${path[1]}`, {
      headers: ask,
      cache: 'no-store',
    });
  } catch {
    return new NextResponse(null, { status: 502 });
  }

  const headers = new Headers({
    'content-security-policy': "default-src 'none'; sandbox",
    'x-content-type-options': 'nosniff',
  });
  for (const name of PASS_ON) {
    const value = photo.headers.get(name);
    if (value) headers.set(name, value);
  }
  // Every upload gets a new name, so a photo never changes under the same address.
  if (photo.ok || photo.status === 304) headers.set('cache-control', 'public, max-age=86400');
  return new NextResponse(photo.body, { status: photo.status, headers });
}
