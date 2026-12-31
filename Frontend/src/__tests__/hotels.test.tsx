import React from 'react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/react';
import { AppShell } from '@/components/AppShell';
import { HotelBookForm } from '@/components/HotelBookForm';
import { HotelBookingClient } from '@/components/HotelBookingClient';
import { validateProxyPath } from '@/lib/bff-helpers';
import { fill, formatBaht, formatMoment, parseStay, stayQuery, todayAtHotel } from '@/lib/hotel';
import { th } from '@/lib/i18n/dictionaries/th';
import type { HotelBooking, HotelOffer, HotelReservation, UserProfile } from '@/lib/types';

const replace = vi.fn();
vi.mock('next/navigation', () => ({
  useRouter: () => ({ push: vi.fn(), refresh: vi.fn(), replace }),
  usePathname: () => '/hotels',
  useSearchParams: () => new URLSearchParams(),
}));

const user = {
  id: 'u1', email: 'me@test.com', display_name: 'สมชาย ใจดี', role: 'user', photo_url: null, phone: '0812345678', gender: null,
  birthday: null, last_sign_in_at: null, created_at: '2026-01-01', favorite_ids: [],
} as UserProfile;

function shell(children: React.ReactNode, hotelsEnabled = true) {
  return (
    <AppShell
      initialUser={user}
      initialLocale="th"
      initialCurrency="THB"
      initialTheme="light"
      announcement={{ active: false, text: null }}
      hotelsEnabled={hotelsEnabled}
    >
      {children}
    </AppShell>
  );
}

/** Answers calls by "METHOD path", and everything else (menu counters) with nothing. */
function api(answers: Record<string, { status?: number; data?: unknown }>) {
  const calls: { key: string; body: unknown }[] = [];
  vi.stubGlobal('fetch', async (url: string, init?: RequestInit) => {
    const key = `${init?.method ?? 'GET'} ${String(url).replace('/api/proxy/', '')}`;
    calls.push({ key, body: typeof init?.body === 'string' ? JSON.parse(init.body) : init?.body });
    const { status = 200, data = null } = answers[key] ?? {};
    const body = status < 400 ? { data } : { error: { code: 'X', message: 'X' } };
    return new Response(JSON.stringify(body), { status });
  });
  return calls;
}

const stay = { checkIn: '2027-02-01', checkOut: '2027-02-03', adults: 2, children: 0 };
const offer = {
  room_type: { id: 7, name: 'ห้องดีลักซ์', name_en: 'Deluxe', max_adults: 2, max_children: 1 },
  nights: 2, available_rooms: 4, average_nightly_rate: 1500, tax_amount: 210.5, total_amount: 3210.5, deposit_amount: 964,
} as HotelOffer;

function booking(patch: Partial<HotelReservation> = {}): HotelBooking {
  const reservation = {
    confirmation_code: 'BF-1', status: 'PENDING', room_type_id: 7, room_type_name: 'ห้องดีลักซ์', room_type_name_en: 'Deluxe',
    check_in_date: '2027-02-01', check_out_date: '2027-02-03', nights: 2, adults: 2, children: 0, total_amount: 3210.5,
    paid_amount: 0, refunded_amount: 0, balance_due: 3210.5, deposit_due: 964, deposit_due_at: '2027-01-01T03:00:00Z',
    free_cancel_until: '2027-01-29', late_cancel_fee_percent: 50, no_show_fee_percent: 100, cancellable: true,
    close_reason: null, payments: [], refunds: [], updated_at: '2026-12-31T00:00:00Z', ...patch,
  } as HotelReservation;
  return {
    id: 'b1', status: reservation.status, check_in_date: '2027-02-01', check_out_date: '2027-02-03',
    created_at: '2026-12-31T00:00:00Z', reservation,
  };
}

const qr = { prompt_pay_id: '0812345678', merchant_name: 'BFhotel', amount: 964, payload: '00020101021229370016A000000677010111' };

afterEach(() => {
  cleanup();
  vi.unstubAllGlobals();
  replace.mockReset();
});

describe('hotel helpers', () => {
  it('reads a stay from the address and refuses dates that cannot be booked', () => {
    const q = { check_in: '2027-02-01', check_out: '2027-02-03', adults: '3', children: '1' };
    expect(parseStay(q, '2026-12-31')).toEqual({ checkIn: '2027-02-01', checkOut: '2027-02-03', adults: 3, children: 1 });
    expect(parseStay({ ...q, adults: '-4', children: 'x' }, '2026-12-31')).toMatchObject({ adults: 2, children: 0 });
    expect(parseStay({ ...q, check_out: '2027-02-01' }, '2026-12-31')).toBeNull();
    expect(parseStay(q, '2027-02-02')).toBeNull();
    expect(parseStay({ ...q, check_in: '2027-02-31' }, '2026-12-31')).toBeNull();
    expect(parseStay({}, '2026-12-31')).toBeNull();
    expect(stayQuery(stay)).toBe('check_in=2027-02-01&check_out=2027-02-03&adults=2&children=0');
  });

  it('uses the day and time at the hotel', () => {
    expect(todayAtHotel(new Date('2026-12-31T18:00:00Z'))).toBe('2027-01-01');
    expect(formatMoment('2027-01-01T03:00:00Z', 'en')).toContain('10:00');
  });

  it('shows satang only when there are any', () => {
    expect(formatBaht(964, 'th')).toBe('฿964');
    expect(formatBaht(3210.5, 'en')).toBe('฿3,210.50');
    expect(fill('{n} คืน {x}', { n: 2 })).toBe('2 คืน {x}');
  });

  it('lets only hotel paths through the proxy', () => {
    expect(validateProxyPath(['hotels', 'search'])).toContain('/api/v1/hotels/search');
    expect(validateProxyPath(['hotel-bookings', 'b1', 'slips'])).toContain('/api/v1/hotel-bookings/b1/slips');
    expect(validateProxyPath(['partner', 'reservations'])).toBeNull();
  });
});

describe('hotel menu', () => {
  it('appears only when the hotel is connected', () => {
    api({});
    const { unmount } = render(shell(null));
    expect(screen.getByText(th.navHotels)).toBeTruthy();
    unmount();
    render(shell(null, false));
    expect(screen.queryByText(th.navHotels)).toBeNull();
  });
});

describe('HotelBookForm', () => {
  const form = (
    <HotelBookForm bookingId="b1" offer={offer} stay={stay} user={user}>
      {null}
    </HotelBookForm>
  );

  it('sends the price the guest saw and opens the booking', async () => {
    const calls = api({ 'POST hotel-bookings': { data: booking() } });
    render(shell(form));
    fireEvent.click(screen.getByText(th.hotelConfirmBooking));
    await waitFor(() => expect(replace).toHaveBeenCalledWith('/hotel-bookings/b1'));
    expect(calls.find((c) => c.key === 'POST hotel-bookings')?.body).toMatchObject({
      id: 'b1', first_name: 'สมชาย', last_name: 'ใจดี', phone: '0812345678', room_type_id: 7, expected_total: 3210.5,
    });
  });

  it('keeps the same booking when the hotel does not answer, and asks for a new search when the price changed', async () => {
    api({ 'POST hotel-bookings': { status: 503 } });
    render(shell(form));
    fireEvent.click(screen.getByText(th.hotelConfirmBooking));
    expect(await screen.findByText(th.hotelErrNoAnswer)).toBeTruthy();

    const calls = api({ 'POST hotel-bookings': { status: 409 } });
    fireEvent.click(screen.getByText(th.hotelConfirmBooking));
    expect(await screen.findByText(th.hotelErrChanged)).toBeTruthy();
    expect(calls.find((c) => c.key === 'POST hotel-bookings')?.body).toMatchObject({ id: 'b1' });
    expect(screen.getByText(th.hotelSearchAgain)).toBeTruthy();
    expect(screen.queryByText(th.hotelConfirmBooking)).toBeNull();
  });
});

describe('HotelBookingClient', () => {
  it('shows the deposit QR at once and sends the slip', async () => {
    const waiting = booking({ payments: [{ amount: 964, status: 'PENDING', sent_at: null }] });
    const calls = api({
      'GET hotel-bookings/b1/promptpay-qr': { data: qr },
      'POST hotel-bookings/b1/slips': { data: waiting },
    });
    render(shell(<HotelBookingClient initial={booking()} />));
    expect(screen.getByTestId('hotel-status').textContent).toBe(th.hotelStatusUnpaid);
    expect(await screen.findByRole('img', { name: 'พร้อมเพย์ 0812345678' })).toBeTruthy();

    const slip = new File(['x'], 'slip.png', { type: 'image/png' });
    fireEvent.change(screen.getByLabelText(th.hotelSlipImage), { target: { files: [slip] } });
    fireEvent.submit(screen.getByText(th.hotelSlipSend).closest('form')!);
    await waitFor(() => expect(screen.getByTestId('hotel-status').textContent).toBe(th.hotelStatusChecking));
    const sent = calls.find((c) => c.key === 'POST hotel-bookings/b1/slips')?.body as FormData;
    expect(sent.get('amount')).toBe('964');
    expect(screen.queryByRole('img', { name: /พร้อมเพย์/ })).toBeNull();
  });

  it('shows the refund before cancelling, and again when it changed', async () => {
    const answers = {
      'GET hotel-bookings/b1/cancellation-quote': { data: { cancellable: true, paid: 964, fee: 0, refund: 964, pending_slips: 0 } },
      'POST hotel-bookings/b1/cancel': { status: 409 } as { status?: number; data?: unknown },
    };
    const calls = api(answers);
    render(shell(<HotelBookingClient initial={booking({ status: 'CONFIRMED', paid_amount: 964, deposit_due: 0, balance_due: 2246.5 })} />));
    fireEvent.click(screen.getByText(th.hotelCancelBooking));
    expect(await screen.findByText('คุณจะได้รับเงินคืน ฿964')).toBeTruthy();
    fireEvent.change(screen.getByLabelText(th.hotelCancelPayout), { target: { value: '0899999999' } });

    fireEvent.click(screen.getByText(th.hotelCancelConfirm));
    expect(await screen.findByText(th.hotelErrRefundChanged)).toBeTruthy();

    answers['POST hotel-bookings/b1/cancel'] = {
      data: booking({ status: 'CANCELLED', cancellable: false, paid_amount: 964, refunds: [{ amount: 964, status: 'PENDING' }] }),
    };
    fireEvent.click(screen.getByText(th.hotelCancelConfirm));
    await waitFor(() => expect(screen.getByTestId('hotel-status').textContent).toBe(th.hotelStatusCancelled));
    expect(calls.at(-1)?.body).toEqual({ reason: '', payout_details: '0899999999', expected_refund: 964 });
    expect(screen.getByText('โรงแรมกำลังคืนเงิน ฿964')).toBeTruthy();
    expect(screen.queryByText(th.hotelCancelBooking)).toBeNull();
  });
});
