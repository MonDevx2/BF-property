import React from 'react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { cleanup, render, screen, waitFor } from '@testing-library/react';
import { NextRequest } from 'next/server';
import { GET, POST } from '@/app/api/auth/hrm/route';
import { AppShell } from '@/components/AppShell';
import { StaffSignIn } from '@/components/StaffSignIn';
import { th } from '@/lib/i18n/dictionaries/th';

const replace = vi.fn();
vi.mock('next/navigation', () => ({
  useRouter: () => ({ push: vi.fn(), refresh: vi.fn(), replace }),
  usePathname: () => '/auth/hrm',
  useSearchParams: () => new URLSearchParams(),
}));

const back = (body: unknown, cookie?: string) =>
  POST(
    new NextRequest('http://localhost:3000/api/auth/hrm', {
      method: 'POST',
      body: JSON.stringify(body),
      headers: { host: 'localhost:3000', origin: 'http://localhost:3000', ...(cookie ? { cookie } : {}) },
    })
  );

afterEach(() => {
  cleanup();
  vi.unstubAllGlobals();
  vi.unstubAllEnvs();
  replace.mockReset();
});

describe('The way to BF-HRM and back', () => {
  it('goes to BF-HRM with a value that the browser keeps', async () => {
    vi.stubEnv('HRM_WEB_URL', 'https://hrm.test/');
    const res = await GET(new NextRequest('http://localhost:3000/api/auth/hrm'));
    const state = res.cookies.get('bf_hrm_state')?.value;
    expect(state?.length).toBeGreaterThan(20);
    expect(res.headers.get('location')).toBe(`https://hrm.test/connect/bfproperty?state=${state}`);
  });

  it('is not there without BF-HRM', async () => {
    vi.stubEnv('HRM_WEB_URL', '');
    expect((await GET(new NextRequest('http://localhost:3000/api/auth/hrm'))).status).toBe(404);
  });

  it('signs in only the browser that started', async () => {
    const api = vi.fn(async () => new Response(JSON.stringify({ data: { access_token: 'a', refresh_token: 'r', expires_in: 900, user: { id: 'u1' } } })));
    vi.stubGlobal('fetch', api);
    expect((await back({ ticket: 't', state: 'one' })).status).toBe(401);
    expect((await back({ ticket: 't', state: 'one' }, 'bf_hrm_state=two')).status).toBe(401);
    expect(api).not.toHaveBeenCalled();

    const res = await back({ ticket: 't', state: 'one' }, 'bf_hrm_state=one');
    expect(res.status).toBe(200);
    expect(res.cookies.get('bf_access_token')?.value).toBe('a');
    expect(res.cookies.get('bf_hrm_state')?.value).toBe('');
    expect(await res.text()).not.toContain('refresh_token');
  });
});

describe('The page BF-HRM sends staff back to', () => {
  const show = (status: number, body: unknown) => {
    window.history.replaceState(null, '', '/auth/hrm#ticket=t1&state=s1');
    const calls: unknown[] = [];
    vi.stubGlobal('fetch', async (url: string, init?: RequestInit) => {
      if (url !== '/api/auth/hrm') return new Response('{"data":null}');
      calls.push(JSON.parse(String(init?.body)));
      return new Response(JSON.stringify(body), { status });
    });
    render(
      <AppShell initialUser={null} initialLocale="th" initialCurrency="THB" initialTheme="light" announcement={{ active: false, text: null }}>
        <StaffSignIn />
      </AppShell>
    );
    return calls;
  };

  it('opens the back office', async () => {
    const calls = show(200, { data: { user: { id: 'u1', role: 'moderator' } } });
    await waitFor(() => expect(replace).toHaveBeenCalledWith('/admin'));
    expect(calls).toEqual([{ ticket: 't1', state: 's1' }]);
    expect(window.location.hash).toBe('');
  });

  it('explains an account that has to be linked first', async () => {
    show(409, { error: { code: 'CONFLICT', message: 'x' } });
    expect(await screen.findByText(th.staffSignInTaken)).toBeTruthy();
  });
});
