import { NextRequest, NextResponse } from 'next/server';

export function middleware(req: NextRequest) {
  const requestHeaders = new Headers(req.headers);
  requestHeaders.set('x-pathname', req.nextUrl.pathname);
  return NextResponse.next({
    request: { headers: requestHeaders },
  });
}

export const config = {
  // Not api/: Next.js cuts a body at 10 MB on every path that comes through here, and photos can be larger.
  matcher: ['/((?!api/|_next/static|_next/image|favicon.ico|images/|fonts/|uploads/).*)'],
};
