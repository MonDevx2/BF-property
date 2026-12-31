import React from 'react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/react';
import sitemap from '@/app/sitemap';
import { AppShell } from '@/components/AppShell';
import { BoostOrdersAdmin } from '@/components/BoostOrdersAdmin';
import { MyPropertiesClient } from '@/components/MyPropertiesClient';
import { th } from '@/lib/i18n/dictionaries/th';
import type { AdminBoostOrder, BoostPayment, Property, UserProfile } from '@/lib/types';

vi.mock('next/navigation', () => ({
  useRouter: () => ({ push: vi.fn(), refresh: vi.fn(), replace: vi.fn() }),
  usePathname: () => '/my-properties',
  useSearchParams: () => new URLSearchParams(),
}));

const user = { id: 'u1', email: 'me@test.com', display_name: 'สมชาย', role: 'user', favorite_ids: [] } as unknown as UserProfile;
const home = {
  id: 'p1', slug: 'home-1', name: 'บ้านสวน', status: 1, price: 4500000, review_status: 'approved', listing_intent: 'sale',
  property_type: 1, province: 'นนทบุรี', outside_images: [], inside_images: [], furniture: [], central_services: [], nearby_places: [],
  is_featured: false, asked_at: null, created_at: '2026-01-01T00:00:00Z', updated_at: '2026-01-01T00:00:00Z',
} as unknown as Property;
const payment: BoostPayment = {
  order: { id: 'o1', property_id: 'p1', listing_name: 'บ้านสวน', amount: 199, days: 7, status: 'waiting', note: null, slip_at: null, created_at: '2026-01-01T00:00:00Z' },
  promptpay_id: '0812345678',
  qr_payload: '00020101021229370016A000000677010111011300668123456785802TH53037645406199.006304205F',
};

function show(children: React.ReactNode, boostPrice?: number) {
  render(
    <AppShell initialUser={user} initialLocale="th" initialCurrency="THB" initialTheme="light" announcement={{ active: false, text: null }} boostPrice={boostPrice}>
      {children}
    </AppShell>
  );
}

/** Answers calls by "METHOD path", and everything else (menu counters) with nothing */
function api(answers: Record<string, unknown>) {
  const calls: { key: string; body: unknown }[] = [];
  vi.stubGlobal('fetch', async (url: string, init?: RequestInit) => {
    const key = `${init?.method ?? 'GET'} ${String(url).replace('/api/proxy/', '')}`;
    calls.push({ key, body: typeof init?.body === 'string' ? JSON.parse(init.body) : init?.body });
    const answer = answers[key];
    if (answer instanceof Response) return answer;
    return new Response(JSON.stringify({ data: answer ?? null }));
  });
  return calls;
}

afterEach(() => {
  cleanup();
  vi.unstubAllGlobals();
});

describe('Is it still available?', () => {
  it('asks on the listing and takes the answer', async () => {
    const calls = api({ 'POST properties/p1/still-available': home });
    show(<MyPropertiesClient initialItems={[{ ...home, asked_at: '2026-03-01T00:00:00Z' }]} analytics={null} />);
    expect(screen.getByText(th.stillAvailableAsk)).toBeTruthy();
    fireEvent.click(screen.getByRole('button', { name: th.stillAvailableYes }));
    await waitFor(() => expect(screen.queryByText(th.stillAvailableAsk)).toBeNull());
    expect(calls.some((c) => c.key === 'POST properties/p1/still-available')).toBe(true);
  });

  it('says why a listing without an answer is hidden, and not for one the owner made private', () => {
    api({});
    show(
      <MyPropertiesClient
        initialItems={[{ ...home, status: 4, asked_at: '2026-03-01T00:00:00Z' }, { ...home, id: 'p2', status: 4 }]}
        analytics={null}
      />
    );
    expect(screen.getAllByText(th.stillAvailableHidden)).toHaveLength(1);
  });
});

describe('Paid boosts', () => {
  it('shows the price, the QR code and sends the slip', async () => {
    const calls = api({
      'POST properties/p1/boost-orders': payment,
      'POST boost-orders/o1/slip': { ...payment.order, status: 'checking' },
    });
    show(<MyPropertiesClient initialItems={[home]} analytics={null} />, 199);
    fireEvent.click(screen.getByRole('button', { name: /ดันประกาศ ฿199/ }));
    expect(await screen.findByRole('img', { name: /0812345678/ })).toBeTruthy();
    const slip = new File(['x'], 'slip.jpg', { type: 'image/jpeg' });
    fireEvent.change(screen.getByLabelText(th.hotelSlipImage), { target: { files: [slip] } });
    fireEvent.submit(screen.getByRole('button', { name: th.hotelSlipSend }).closest('form')!);
    expect(await screen.findByText(th.boostChecking)).toBeTruthy();
    expect((calls.find((c) => c.key.endsWith('/slip'))?.body as FormData).get('slip')).toBeInstanceOf(File);
  });

  it('is not for sale without a price', () => {
    api({});
    show(<MyPropertiesClient initialItems={[home]} analytics={null} />);
    expect(screen.queryByRole('button', { name: /ดันประกาศ/ })).toBeNull();
  });

  it('lets an admin turn a slip down with a reason', async () => {
    const order = { ...payment.order, status: 'checking', slip: 'data:image/jpeg;base64,x', listing_slug: 'home-1', owner_name: 'สมชาย', owner_email: 'me@test.com', slip_at: '2026-01-01T00:00:00Z', decided_at: null } as AdminBoostOrder;
    const calls = api({ 'GET admin/boost-orders': [order], 'PATCH admin/boost-orders/o1': new Response(null, { status: 204 }) });
    const count = vi.fn();
    show(<BoostOrdersAdmin onCountChange={count} />, 199);
    fireEvent.click(await screen.findByRole('button', { name: th.adminBoostReject }));
    expect(count).toHaveBeenCalledWith(1);
    fireEvent.change(screen.getByLabelText(th.adminBoostRejectPlaceholder), { target: { value: 'ยอดไม่ตรง' } });
    fireEvent.submit(screen.getByLabelText(th.adminBoostRejectPlaceholder).closest('form')!);
    await waitFor(() =>
      expect(calls.find((c) => c.key.startsWith('PATCH'))?.body).toEqual({ approve: false, note: 'ยอดไม่ตรง' })
    );
  });
});

describe('Sitemap', () => {
  it('lists every public listing', async () => {
    const all = Array.from({ length: 120 }, (_, i) => ({ slug: `home-${i}`, updated_at: '2026-05-01T00:00:00Z' }));
    vi.stubGlobal('fetch', async () => new Response(JSON.stringify({ data: all })));
    const urls = (await sitemap()).map((r) => r.url);
    expect(urls.filter((u) => u.includes('/properties/home-'))).toHaveLength(120);
  });

  it('still has the fixed pages when the API is down', async () => {
    vi.stubGlobal('fetch', async () => Promise.reject(new Error('down')));
    expect((await sitemap()).length).toBeGreaterThan(3);
  });
});
