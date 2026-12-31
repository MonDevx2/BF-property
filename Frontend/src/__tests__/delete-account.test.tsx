import React from 'react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/react';
import { AppShell } from '@/components/AppShell';
import { DeleteAccountForm } from '@/components/DeleteAccountForm';
import { th } from '@/lib/i18n/dictionaries/th';
import type { UserProfile } from '@/lib/types';

const push = vi.fn();
vi.mock('next/navigation', () => ({
  useRouter: () => ({ push, refresh: vi.fn(), replace: vi.fn() }),
  usePathname: () => '/account/delete',
  useSearchParams: () => new URLSearchParams(),
}));

const user = { id: 'u1', email: 'me@test.com', display_name: 'สมชาย', role: 'user', favorite_ids: [] } as unknown as UserProfile;

function open(who: UserProfile | null, status = 204) {
  const calls: { url: string; body: unknown }[] = [];
  vi.stubGlobal('fetch', async (url: string, init?: RequestInit) => {
    calls.push({ url: String(url), body: typeof init?.body === 'string' ? JSON.parse(init.body) : undefined });
    if (!String(url).endsWith('delete-account')) return new Response('{"data":null}');
    if (status === 204) return new Response(null, { status });
    return new Response('{"error":{"code":"X","message":"X"}}', { status });
  });
  render(
    <AppShell initialUser={who} initialLocale="th" initialCurrency="THB" initialTheme="light" announcement={{ active: false, text: null }}>
      <DeleteAccountForm />
    </AppShell>
  );
  return calls;
}

function confirmWith(password: string) {
  fireEvent.change(screen.getByLabelText(th.deleteAccountPassword), { target: { value: password } });
  fireEvent.click(screen.getByRole('button', { name: th.deleteAccountBtn }));
}

afterEach(() => {
  cleanup();
  vi.unstubAllGlobals();
  push.mockReset();
});

describe('Deleting an account', () => {
  it('asks a visitor to sign in first', () => {
    open(null);
    expect(screen.queryByLabelText(th.deleteAccountPassword)).toBeNull();
  });

  it('sends the password, signs out and leaves the page', async () => {
    const calls = open(user);
    confirmWith('Password123!');
    await waitFor(() => expect(push).toHaveBeenCalledWith('/'));
    expect(calls.find((c) => c.url.endsWith('auth/delete-account'))?.body).toEqual({ password: 'Password123!' });
    expect(calls.some((c) => c.url === '/api/auth/logout')).toBe(true);
  });

  it.each([
    [400, th.deleteAccountWrongPassword],
    [409, th.deleteAccountLastAdmin],
  ])('explains a refusal (%i)', async (status, text) => {
    open(user, status);
    confirmWith('nope');
    expect(await screen.findByText(text)).toBeTruthy();
    expect(push).not.toHaveBeenCalled();
  });
});
