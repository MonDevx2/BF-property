import type { Dictionary } from './i18n/dictionaries/th';
import type { HotelBooking, HotelReservation, HotelRoomType, Locale } from './types';

const INTL: Record<Locale, string> = { th: 'th-TH', en: 'en-GB', zh: 'zh-CN' };
/** The hotel's days and deadlines, wherever the visitor is. */
const ZONE = 'Asia/Bangkok';

export interface Stay {
  checkIn: string;
  checkOut: string;
  adults: number;
  children: number;
}

export function todayAtHotel(now = new Date()): string {
  return new Intl.DateTimeFormat('en-CA', { timeZone: ZONE }).format(now);
}

export function addDays(day: string, days: number): string {
  const d = new Date(`${day}T00:00:00Z`);
  d.setUTCDate(d.getUTCDate() + days);
  return d.toISOString().slice(0, 10);
}

export function nightsBetween(checkIn: string, checkOut: string): number {
  return Math.round((Date.parse(checkOut) - Date.parse(checkIn)) / 86_400_000);
}

function isDay(v: string | undefined): v is string {
  if (!v || !/^\d{4}-\d{2}-\d{2}$/.test(v) || Number.isNaN(Date.parse(v))) return false;
  return addDays(v, 0) === v;
}

function count(v: string | undefined, min: number, fallback: number): number {
  const n = Number(v);
  return v && Number.isInteger(n) && n >= min && n <= 10 ? n : fallback;
}

/** The stay in a page address, or null when it has no dates that can be booked. */
export function parseStay(
  q: { check_in?: string; check_out?: string; adults?: string; children?: string },
  today = todayAtHotel()
): Stay | null {
  if (!isDay(q.check_in) || !isDay(q.check_out)) return null;
  if (q.check_in < today || q.check_out <= q.check_in) return null;
  return {
    checkIn: q.check_in,
    checkOut: q.check_out,
    adults: count(q.adults, 1, 2),
    children: count(q.children, 0, 0),
  };
}

export function stayQuery(stay: Stay): string {
  return new URLSearchParams({
    check_in: stay.checkIn,
    check_out: stay.checkOut,
    adults: String(stay.adults),
    children: String(stay.children),
  }).toString();
}

/** What the hotel charges, to the satang. Payments are always in baht. */
export function formatBaht(amount: number, locale: Locale): string {
  const digits = Number.isInteger(amount) ? 0 : 2;
  return `฿${new Intl.NumberFormat(INTL[locale], { minimumFractionDigits: digits, maximumFractionDigits: digits }).format(amount)}`;
}

export function formatDay(day: string, locale: Locale): string {
  return new Intl.DateTimeFormat(INTL[locale], { day: 'numeric', month: 'short', year: 'numeric', timeZone: 'UTC' }).format(
    new Date(`${day}T00:00:00Z`)
  );
}

export function formatMoment(iso: string, locale: Locale): string {
  return new Intl.DateTimeFormat(INTL[locale], {
    day: 'numeric', month: 'short', year: 'numeric', hour: '2-digit', minute: '2-digit', hour12: false, timeZone: ZONE,
  }).format(new Date(iso));
}

/** Puts values into the {gaps} of a dictionary text. */
export function fill(text: string, values: Record<string, string | number>): string {
  return text.replace(/\{(\w+)\}/g, (gap, name: string) => String(values[name] ?? gap));
}

export function roomName(room: Pick<HotelRoomType, 'name' | 'name_en'>, locale: Locale): string {
  return locale === 'th' ? room.name : room.name_en || room.name;
}

export function bookedRoomName(r: HotelReservation, locale: Locale): string {
  return roomName({ name: r.room_type_name, name_en: r.room_type_name_en }, locale);
}

/** What the guest owes now: the deposit while one is due, then the rest. */
export function amountDue(r: HotelReservation): number {
  return r.deposit_due > 0 ? r.deposit_due : r.balance_due;
}

export function hasPendingSlip(r: HotelReservation): boolean {
  return r.payments.some((p) => p.status === 'PENDING');
}

export function hotelStatus(booking: HotelBooking, dict: Dictionary): { label: string; badge: string } {
  const r = booking.reservation;
  switch (booking.status) {
    case 'SENDING':
      return { label: dict.hotelStatusSending, badge: 'badge-negotiating' };
    case 'FAILED':
      return { label: dict.hotelStatusFailed, badge: 'badge-sold' };
    case 'PENDING':
      return r && hasPendingSlip(r)
        ? { label: dict.hotelStatusChecking, badge: 'badge-negotiating' }
        : { label: dict.hotelStatusUnpaid, badge: 'badge-negotiating' };
    case 'CONFIRMED':
      return { label: dict.hotelStatusConfirmed, badge: 'badge-ready' };
    case 'CHECKED_IN':
      return { label: dict.hotelStatusCheckedIn, badge: 'badge-ready' };
    case 'CHECKED_OUT':
      return { label: dict.hotelStatusCheckedOut, badge: 'badge-private' };
    case 'CANCELLED':
      return { label: dict.hotelStatusCancelled, badge: 'badge-sold' };
    case 'NO_SHOW':
      return { label: dict.hotelStatusNoShow, badge: 'badge-sold' };
    default:
      return { label: booking.status, badge: 'badge-private' };
  }
}
