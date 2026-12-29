import { NextRequest, NextResponse } from 'next/server';

export async function POST(req: NextRequest) {
  const body = await req.json().catch(() => ({}));
  const res = NextResponse.json({ data: { ok: true } }, { status: 200 });
  const opts = {
    path: '/',
    sameSite: 'lax' as const,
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
