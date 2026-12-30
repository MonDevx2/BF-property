import { NextRequest, NextResponse } from 'next/server';
import { API_INTERNAL_BASE, clearAuthCookies } from '@/lib/bff-helpers';

export async function POST(req: NextRequest) {
  const accessToken = req.cookies.get('bf_access_token')?.value;
  const refreshToken = req.cookies.get('bf_refresh_token')?.value;
  if (accessToken) {
    await fetch(`${API_INTERNAL_BASE}/auth/logout`, {
      method: 'POST',
      headers: {
        Authorization: `Bearer ${accessToken}`,
        'Content-Type': 'application/json',
      },
      body: JSON.stringify({ refresh_token: refreshToken }),
      cache: 'no-store',
    }).catch(() => undefined);
  }
  const res = NextResponse.json({ data: { ok: true } }, { status: 200 });
  clearAuthCookies(res);
  return res;
}
