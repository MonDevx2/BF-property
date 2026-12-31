import React from 'react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/react';
import { AppShell } from '@/components/AppShell';
import { ResetPasswordForm } from '@/components/AuthForms';
import { NewsletterCard, VerifyEmailCard } from '@/components/MailLinks';
import { PushToggle } from '@/components/PushToggle';
import { th } from '@/lib/i18n/dictionaries/th';
import type { UserProfile } from '@/lib/types';

vi.mock('next/navigation', () => ({
  useRouter: () => ({ push: vi.fn(), refresh: vi.fn(), replace: vi.fn() }),
  usePathname: () => '/notifications',
  useSearchParams: () => new URLSearchParams(),
}));

const user = {
  id: 'u1', email: 'me@test.com', display_name: 'สมชาย ใจดี', role: 'user', favorite_ids: [],
} as unknown as UserProfile;

function show(children: React.ReactNode, who: UserProfile | null = null) {
  return render(
    <AppShell
      initialUser={who}
      initialLocale="th"
      initialCurrency="THB"
      initialTheme="light"
      announcement={{ active: false, text: null }}
      hotelsEnabled={false}
    >
      {children}
    </AppShell>
  );
}

/** Answers calls by "METHOD path", and everything else (menu counters) with nothing */
function api(answers: Record<string, { status?: number; data?: unknown }> = {}) {
  const calls: { key: string; body: unknown }[] = [];
  vi.stubGlobal('fetch', async (url: string, init?: RequestInit) => {
    const key = `${init?.method ?? 'GET'} ${String(url).replace('/api/proxy/', '')}`;
    calls.push({ key, body: typeof init?.body === 'string' ? JSON.parse(init.body) : undefined });
    const { status = 200, data = null } = answers[key] ?? {};
    if (status === 204) return new Response(null, { status });
    const body = status < 400 ? { data } : { error: { code: 'X', message: 'X' } };
    return new Response(JSON.stringify(body), { status });
  });
  const to = (key: string) => calls.filter((c) => c.key === key);
  return { to };
}

const openLink = (hash: string) => window.history.replaceState(null, '', `/page${hash}`);

/** A browser that can show push alerts */
function pushBrowser(permission: NotificationPermission) {
  let sub: { endpoint: string; toJSON: () => object; unsubscribe: () => Promise<boolean> } | null = null;
  const subscribe = vi.fn(async () => {
    sub = {
      endpoint: 'https://fcm.googleapis.com/fcm/send/abc',
      toJSON: () => ({ endpoint: 'https://fcm.googleapis.com/fcm/send/abc', keys: { p256dh: 'pub', auth: 'sec' } }),
      unsubscribe: async () => {
        sub = null;
        return true;
      },
    };
    return sub;
  });
  const worker = { pushManager: { getSubscription: async () => sub, subscribe } };
  vi.stubGlobal('Notification', { requestPermission: async () => permission });
  vi.stubGlobal('PushManager', class {});
  Object.defineProperty(navigator, 'serviceWorker', {
    configurable: true,
    value: { register: vi.fn(async () => worker), getRegistration: async () => worker, ready: Promise.resolve(worker) },
  });
  return { subscribe };
}

afterEach(() => {
  cleanup();
  vi.unstubAllGlobals();
  localStorage.clear();
  openLink('');
  Reflect.deleteProperty(navigator, 'serviceWorker');
});

describe('Links from the mails', () => {
  it('sets a new password with the secret from the link, and takes it out of the address', async () => {
    const { to } = api();
    openLink('#token=abc123');
    show(<ResetPasswordForm />);
    expect(window.location.href).not.toContain('abc123');

    fireEvent.change(await screen.findByLabelText(th.newPassword), { target: { value: 'NewPassword1!' } });
    fireEvent.click(screen.getByRole('button', { name: th.saveChanges }));
    expect(await screen.findByText(th.resetPasswordDone)).toBeTruthy();
    expect(to('POST auth/reset-password')[0].body).toEqual({ token: 'abc123', new_password: 'NewPassword1!' });
  });

  it('asks for a new link when the old one is too old', async () => {
    api({ 'POST auth/reset-password': { status: 400 } });
    openLink('#token=old');
    show(<ResetPasswordForm />);
    fireEvent.change(await screen.findByLabelText(th.newPassword), { target: { value: 'NewPassword1!' } });
    fireEvent.click(screen.getByRole('button', { name: th.saveChanges }));
    expect(await screen.findByText(th.linkInvalid)).toBeTruthy();
    expect(screen.getByLabelText(th.contactEmail)).toBeTruthy();
  });

  it('says that the mail is on its way, without saying whether the account exists', async () => {
    api({ 'POST auth/forgot-password': { data: { message: 'ok' } } });
    show(<ResetPasswordForm />);
    fireEvent.change(screen.getByLabelText(th.contactEmail), { target: { value: 'me@test.com' } });
    fireEvent.click(screen.getByRole('button', { name: th.confirm }));
    expect(await screen.findByText(th.resetPasswordSent)).toBeTruthy();
  });

  it('confirms the email when the page opens', async () => {
    const { to } = api();
    openLink('#token=v1');
    show(<VerifyEmailCard />);
    expect(await screen.findByText(th.verifyEmailDone)).toBeTruthy();
    expect(to('POST auth/verify-email').map((c) => c.body)).toEqual([{ token: 'v1' }]);
  });

  it('waits for a press before it changes the newsletter', async () => {
    const { to } = api();
    openLink('#leave=n1');
    show(<NewsletterCard />);
    const button = await screen.findByRole('button', { name: th.newsletterLeaveBtn });
    expect(to('POST subscriptions/unsubscribe')).toHaveLength(0);
    fireEvent.click(button);
    expect(await screen.findByText(th.newsletterLeft)).toBeTruthy();
    expect(to('POST subscriptions/unsubscribe')[0].body).toEqual({ token: 'n1' });
  });
});

describe('Push alerts in the browser', () => {
  it('registers this browser with its own keys', async () => {
    const { subscribe } = pushBrowser('granted');
    const { to } = api({
      'GET notifications/devices': { data: [] },
      'GET notifications/push-config': { data: { web_public_key: 'BKey', mobile: false } },
    });
    show(<PushToggle />, user);
    fireEvent.click(await screen.findByRole('button', { name: th.pushTurnOn }));
    expect(await screen.findByRole('button', { name: th.pushTurnOff })).toBeTruthy();
    expect(subscribe).toHaveBeenCalledWith({ userVisibleOnly: true, applicationServerKey: 'BKey' });
    expect(to('POST notifications/devices')[0].body).toEqual({
      platform: 'web',
      endpoint_or_token: 'https://fcm.googleapis.com/fcm/send/abc',
      p256dh: 'pub',
      auth_secret: 'sec',
    });
  });

  it('stays off when the visitor says no', async () => {
    pushBrowser('denied');
    const { to } = api({ 'GET notifications/devices': { data: [] } });
    show(<PushToggle />, user);
    fireEvent.click(await screen.findByRole('button', { name: th.pushTurnOn }));
    expect(await screen.findByText(th.pushBlocked)).toBeTruthy();
    expect(to('POST notifications/devices')).toHaveLength(0);
  });

  it('has no switch in a browser without push', async () => {
    api();
    show(<PushToggle />, user);
    expect(await screen.findByText(th.pushUnsupported)).toBeTruthy();
    expect(screen.queryByRole('button', { name: th.pushTurnOn })).toBeNull();
  });
});

describe('The language of mails and alerts', () => {
  it('reaches the server once per account and language', async () => {
    const { to } = api({ 'PUT users/me/locale': { status: 204 } });
    show(<p>page</p>, user);
    await waitFor(() => expect(localStorage.getItem('bf_locale_sent')).toBe('u1:th'));
    cleanup();
    show(<p>page</p>, user);
    expect(to('PUT users/me/locale').map((c) => c.body)).toEqual([{ locale: 'th' }]);
  });
});
