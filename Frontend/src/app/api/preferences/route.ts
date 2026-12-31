import { NextRequest, NextResponse } from 'next/server';
import { isSecureRequest, readJson, verifyCsrfOrigin } from '@/lib/bff-helpers';

export async function POST(req: NextRequest) {
  if (!verifyCsrfOrigin(req)) {
    return NextResponse.json(
      { error: { code: 'CSRF_FORBIDDEN', message: 'Cross-site request blocked' } },
      { status: 403 }
    );
  }
  const body = (await readJson(req)) ?? {};
  const res = NextResponse.json({ data: { ok: true } }, { status: 200 });
  const opts = {
    path: '/',
    sameSite: 'lax' as const,
    secure: isSecureRequest(req),
    maxAge: 60 * 60 * 24 * 365,
  };
  if (body.lang === 'th' || body.lang === 'en' || body.lang === 'zh') {
    res.cookies.set('bf_lang', body.lang, opts);
  }
  if (body.currency === 'THB' || body.currency === 'USD' || body.currency === 'CNY') {
    res.cookies.set('bf_currency', body.currency, opts);
  }
  if (body.theme === 'light' || body.theme === 'dark') {
    res.cookies.set('bf_theme', body.theme, opts);
  }
  return res;
}
