import React from 'react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { AppShell } from '@/components/AppShell';
import { RentalBillClient } from '@/components/RentalBillClient';
import { RentalClient } from '@/components/RentalClient';
import { RentalForm } from '@/components/RentalForm';
import { RentalJoinCard } from '@/components/RentalJoinCard';
import { isUploadPath, validateProxyPath } from '@/lib/bff-helpers';
import { billStatus, isPromptpayId, meterAmount, toSatang } from '@/lib/rentals';
import { en } from '@/lib/i18n/dictionaries/en';
import { th } from '@/lib/i18n/dictionaries/th';
import type { Rental, RentalBill, RentalDetail, UserProfile } from '@/lib/types';

const push = vi.fn();
const router = { push, refresh: vi.fn(), replace: vi.fn(), back: vi.fn() };
vi.mock('next/navigation', () => ({
  useRouter: () => router,
  usePathname: () => '/rentals',
  useSearchParams: () => new URLSearchParams(),
}));

const user = { id: 'u1', email: 'me@test.com', display_name: 'สมชาย', role: 'user', favorite_ids: [] } as unknown as UserProfile;
const rental: Rental = {
  id: 'r1', is_owner: true, tenant_joined: false, invite_until: null, property_id: null, property_slug: null, room: 'ห้อง 204',
  owner_name: 'เจ้าของ', tenant_name: 'สมหญิง', tenant_phone: '', rent: 8500, deposit: 17000, water_rate: 1800, power_rate: 750,
  water_start: 100, power_start: 2000, bill_day: 5, days_to_pay: 5, promptpay_id: '0812345678', starts_on: '2026-01-05', ends_on: null,
  next_bill_on: '2027-02-05', ended_on: null, deposit_returned: null, end_note: null,
};
const bill: RentalBill = {
  id: 'b1', rental_id: 'r1', month: '2027-01-01', rent: 8500, water_from: 100, water_to: null, water_rate: null, water_amount: 0,
  power_from: 2000, power_to: null, power_rate: null, power_amount: 0, extras: [], total: 8500, status: 'draft', due_on: '2099-01-10',
  issued_at: null, has_slip: false, slip_at: null, note: null, paid_at: null, paid_how: null,
};
const sent: RentalBill = { ...bill, water_to: 112, water_rate: 1800, water_amount: 216, power_to: 2131, power_rate: 750, power_amount: 983, total: 9699, status: 'waiting' };
const detail = (change: Partial<RentalDetail> = {}): RentalDetail => ({ rental, bills: [], repairs: [], files: [], ...change });

function show(children: React.ReactNode, as: UserProfile | null = user) {
  render(
    <AppShell initialUser={as} initialLocale="th" initialCurrency="THB" initialTheme="light" announcement={{ active: false, text: null }}>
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
    if (answer instanceof Response) return answer.clone();
    return new Response(JSON.stringify({ data: answer ?? null }));
  });
  return calls;
}

afterEach(() => {
  cleanup();
  sessionStorage.clear();
  push.mockClear();
  vi.unstubAllGlobals();
});

describe('Rental numbers', () => {
  it('charges a meter the way the server does', () => {
    expect(meterAmount(100, 112, 1800)).toBe(216);
    expect(meterAmount(2000, 2131, 750)).toBe(983);
    expect(meterAmount(0, 1, 749)).toBe(7);
    expect(meterAmount(10, 9, 700)).toBeNull();
    expect(meterAmount(10, null, 700)).toBeNull();
  });

  it('reads rates and PromptPay numbers', () => {
    expect([toSatang('7.5'), toSatang('18'), toSatang(''), toSatang('0'), toSatang('2000')]).toEqual([750, 1800, null, null, null]);
    expect(['081-234-5678', '1234567890123', '123456789012345'].every(isPromptpayId)).toBe(true);
    expect(['1812345678', '08123', ''].some(isPromptpayId)).toBe(false);
  });

  it('is late the day after, not on the day', () => {
    const due = { ...sent, due_on: '2027-01-10' };
    expect(billStatus(due, en, '2027-01-10').label).toBe(en.rentalBillWaiting);
    expect(billStatus(due, en, '2027-01-11').label).toBe(en.rentalBillLate);
    expect(billStatus({ ...due, status: 'checking' }, en, '2027-02-11').label).toBe(en.rentalBillChecking);
  });
});

describe('The way through the website', () => {
  it('lets forms with files through, and only those', () => {
    for (const path of ['rentals/x/files', 'rentals/x/repairs', 'rental-bills/x/slip', 'boost-orders/x/slip', 'hotel-bookings/x/slips', 'users/me/avatar', 'uploads/images']) {
      expect(isUploadPath(path.split('/')), path).toBe(true);
      expect(validateProxyPath(path.split('/')), path).toBeTruthy();
    }
    for (const path of ['rentals', 'rentals/x', 'rentals/x/end', 'rental-bills/x/decide', 'rental-repairs/x', 'auth/login']) {
      expect(isUploadPath(path.split('/')), path).toBe(false);
    }
  });
});

describe('A new rental', () => {
  it('sends rates in satang and marks the listing as rented', async () => {
    const calls = api({ 'POST rentals': rental });
    show(<RentalForm listing={{ id: 'p1', name: 'คอนโดลาดพร้าว', price: 12000, status: 1 }} />);
    fireEvent.change(screen.getByLabelText(th.rentalTenantName), { target: { value: 'สมหญิง' } });
    fireEvent.change(screen.getByLabelText(th.rentalPromptpay), { target: { value: '1234' } });
    fireEvent.click(screen.getByLabelText(th.rentalPowerByMeter));
    fireEvent.change(screen.getByLabelText(`${th.rentalPowerByMeter}: ${th.rentalRate}`), { target: { value: '7.5' } });
    fireEvent.change(screen.getByLabelText(`${th.rentalPowerByMeter}: ${th.rentalMeterStart}`), { target: { value: '2000' } });
    const form = screen.getByRole('button', { name: th.rentalAdd }).closest('form')!;
    fireEvent.submit(form);
    expect(screen.getByRole('alert').textContent).toBe(th.rentalErrPromptpay);
    fireEvent.change(screen.getByLabelText(th.rentalPromptpay), { target: { value: '081-234-5678' } });
    fireEvent.submit(form);
    await waitFor(() => expect(push).toHaveBeenCalledWith('/rentals/r1'));
    expect(calls.find((c) => c.key === 'POST rentals')?.body).toMatchObject({
      property_id: 'p1', room: 'คอนโดลาดพร้าว', rent: 12000, deposit: 0, power_rate: 750, power_start: 2000, water_rate: null, ends_on: null,
    });
    expect(calls.find((c) => c.key === 'PATCH properties/p1/status')?.body).toEqual({ status: 3 });
  });
});

describe('A bill', () => {
  it('adds up while the owner types the meters, then goes out', async () => {
    const calls = api({ 'PUT rental-bills/b1': sent, 'GET rental-bills/b1': { rental, bill: sent, qr_payload: 'x' } });
    show(<RentalBillClient initial={{ rental, bill, qr_payload: null }} />);
    const send = screen.getByRole('button', { name: th.rentalBillSend }) as HTMLButtonElement;
    expect(send.disabled).toBe(true);
    fireEvent.change(screen.getByLabelText(`${th.rentalLineWater}: ${th.rentalMeterTo}`), { target: { value: '112' } });
    fireEvent.change(screen.getByLabelText(`${th.rentalLinePower}: ${th.rentalMeterTo}`), { target: { value: '2131' } });
    fireEvent.click(screen.getByRole('button', { name: th.rentalExtraAdd }));
    fireEvent.change(screen.getByLabelText(th.rentalExtraLabel), { target: { value: 'ส่วนลด' } });
    fireEvent.change(screen.getByLabelText(th.rentalExtraAmount), { target: { value: '-200' } });
    expect(screen.getByTestId('bill-total').textContent).toBe('฿9,499');
    fireEvent.submit(send.closest('form')!);
    await waitFor(() => expect(screen.getByTestId('bill-status').textContent).toBe(th.rentalBillWaiting));
    expect(calls.find((c) => c.key.startsWith('PUT'))?.body).toMatchObject({
      rent: 8500, water_from: 100, water_to: 112, power_from: 2000, power_to: 2131, extras: [{ label: 'ส่วนลด', amount: -200 }], issue: true,
    });
  });

  it('shows the tenant a QR code and takes the slip', async () => {
    const mine = { ...rental, is_owner: false };
    const checking = { ...sent, status: 'checking' as const, has_slip: true };
    const calls = api({ 'POST rental-bills/b1/slip': checking, 'GET rental-bills/b1': { rental: mine, bill: checking, qr_payload: null } });
    show(<RentalBillClient initial={{ rental: mine, bill: { ...sent, status: 'rejected', note: 'ยอดไม่ครบ' }, qr_payload: '000201' }} />);
    expect(screen.getByText('ยอดไม่ครบ', { exact: false })).toBeTruthy();
    expect(screen.getByRole('img', { name: /0812345678/ })).toBeTruthy();
    expect(screen.queryByRole('button', { name: th.rentalMarkCash })).toBeNull();
    const slip = new File(['x'], 'slip.jpg', { type: 'image/jpeg' });
    fireEvent.change(screen.getByLabelText(th.hotelSlipImage), { target: { files: [slip] } });
    fireEvent.submit(screen.getByRole('button', { name: th.slipSend }).closest('form')!);
    await waitFor(() => expect(screen.getByTestId('bill-status').textContent).toBe(th.rentalBillChecking));
    expect((calls.find((c) => c.key.endsWith('/slip'))?.body as FormData).get('slip')).toBeInstanceOf(File);
  });

  it('asks before the owner marks it as paid', async () => {
    const paid = { ...sent, status: 'paid' as const, paid_at: '2027-01-08T03:00:00Z', paid_how: 'cash' as const };
    const calls = api({ 'POST rental-bills/b1/paid': paid, 'GET rental-bills/b1': { rental, bill: paid, qr_payload: null } });
    show(<RentalBillClient initial={{ rental, bill: sent, qr_payload: 'x' }} />);
    fireEvent.click(screen.getByRole('button', { name: th.rentalMarkCash }));
    expect(calls.some((c) => c.key.endsWith('/paid'))).toBe(false);
    fireEvent.click(within(screen.getByRole('dialog', { name: th.rentalMarkCash })).getByRole('button', { name: th.rentalMarkCash }));
    expect(await screen.findByText(th.rentalReceiptTitle)).toBeTruthy();
    expect(calls.find((c) => c.key.endsWith('/paid'))?.body).toEqual({ how: 'cash' });
  });
});

describe('The invitation', () => {
  it('gives the owner a link with the code behind the #', async () => {
    api({ 'POST rentals/r1/invite': { code: 'abc123', until: '2027-01-15T00:00:00Z' } });
    show(<RentalClient initial={detail()} />);
    fireEvent.click(screen.getByRole('button', { name: th.rentalInviteMake }));
    expect((await screen.findByTestId('invite-link')).textContent).toBe(`${window.location.origin}/rentals/join#code=abc123`);
  });

  it('keeps the code while the tenant signs in, then joins', async () => {
    window.location.hash = '#code=abc123';
    const calls = api({
      'POST rentals/invitations/look': { room: 'ห้อง 204', owner_name: 'เจ้าของ', tenant_name: 'สมหญิง', rent: 8500, starts_on: '2026-01-05' },
      'POST rentals/invitations/accept': { ...rental, is_owner: false },
    });
    show(<RentalJoinCard />, null);
    expect(await screen.findByText(th.rentalJoinSignIn)).toBeTruthy();
    expect(window.location.hash).toBe('');
    expect(calls.some((c) => c.key.includes('look'))).toBe(false);
    cleanup();
    show(<RentalJoinCard />);
    fireEvent.click(await screen.findByRole('button', { name: th.rentalJoinButton }));
    await waitFor(() => expect(push).toHaveBeenCalledWith('/rentals/r1'));
    expect(calls.find((c) => c.key.includes('accept'))?.body).toEqual({ code: 'abc123' });
    expect(sessionStorage.length).toBe(0);
  });

  it('says when the link is used up', async () => {
    window.location.hash = '#code=old';
    api({ 'POST rentals/invitations/look': new Response(JSON.stringify({ error: {} }), { status: 404 }) });
    show(<RentalJoinCard />);
    expect((await screen.findByRole('alert')).textContent).toBe(th.rentalJoinBad);
  });
});

describe('Repairs', () => {
  const repair = {
    id: 'x1', by_owner: false, title: 'ก๊อกน้ำรั่ว', detail: '', status: 'new' as const, visit_on: null, answer: '', photos: ['ph1'], created_at: '2027-01-02T00:00:00Z',
  };

  it('are reported by the tenant with photos', async () => {
    const mine = { ...rental, is_owner: false };
    const calls = api({ 'POST rentals/r1/repairs': repair, 'GET rentals/r1': detail({ rental: mine, repairs: [repair] }) });
    show(<RentalClient initial={detail({ rental: mine })} />);
    fireEvent.click(screen.getByRole('button', { name: th.rentalRepairAdd }));
    fireEvent.change(screen.getByLabelText(th.rentalRepairTitle), { target: { value: 'ก๊อกน้ำรั่ว' } });
    const photos = [1, 2, 3, 4].map((n) => new File(['x'], `${n}.jpg`, { type: 'image/jpeg' }));
    fireEvent.change(screen.getByLabelText(th.rentalRepairPhotos), { target: { files: photos } });
    fireEvent.submit(screen.getByRole('button', { name: th.rentalRepairSend }).closest('form')!);
    const picture = (await screen.findByAltText(th.rentalRepairPhoto)) as HTMLImageElement;
    expect(picture.src).toContain('/api/proxy/rental-repairs/x1/photos/ph1');
    const body = calls.find((c) => c.key === 'POST rentals/r1/repairs')?.body as FormData;
    expect(body.get('title')).toBe('ก๊อกน้ำรั่ว');
    expect(screen.queryByRole('button', { name: th.rentalRepairPlan })).toBeNull();
  });

  it('are planned by the owner', async () => {
    const calls = api({ 'PATCH rental-repairs/x1': repair, 'GET rentals/r1': detail({ repairs: [{ ...repair, status: 'planned', visit_on: '2027-02-05' }] }) });
    show(<RentalClient initial={detail({ repairs: [repair] })} />);
    fireEvent.change(screen.getByLabelText(th.rentalRepairVisit), { target: { value: '2027-02-05' } });
    fireEvent.change(screen.getByLabelText(th.rentalRepairAnswer), { target: { value: 'ช่างไปบ่ายสอง' } });
    fireEvent.click(screen.getByRole('button', { name: th.rentalRepairPlan }));
    expect(await screen.findByText(th.rentalRepairPlanned)).toBeTruthy();
    expect(calls.find((c) => c.key.startsWith('PATCH'))?.body).toEqual({ status: 'planned', visit_on: '2027-02-05', answer: 'ช่างไปบ่ายสอง' });
  });
});
