import type { Dictionary } from './i18n/dictionaries/th';
import type { Locale, RentalBill, RentalRepair } from './types';
import { formatBaht, todayAtHotel } from './hotel';

const INTL: Record<Locale, string> = { th: 'th-TH', en: 'en-GB', zh: 'zh-CN' };

/** Rents follow the calendar in Thailand, like the server that writes the bills. */
export const todayInThailand = todayAtHotel;

export function formatMonth(day: string, locale: Locale): string {
  return new Intl.DateTimeFormat(INTL[locale], { month: 'long', year: 'numeric', timeZone: 'UTC' }).format(
    new Date(`${day}T00:00:00Z`)
  );
}

/** Satang for one unit, as the baht people write */
export function formatRate(satang: number, locale: Locale): string {
  return formatBaht(satang / 100, locale);
}

/** "7.5" baht as 750 satang, or null when it is not a price */
export function toSatang(text: string): number | null {
  const satang = Math.round(Number(text) * 100);
  return text.trim() && satang >= 1 && satang <= 100_000 ? satang : null;
}

/** The same three kinds of account the server accepts */
export function isPromptpayId(text: string): boolean {
  const digits = text.replace(/\D/g, '');
  return (digits.length === 10 && digits.startsWith('0')) || digits.length === 13 || digits.length === 15;
}

/** One meter in whole baht, or null while a number is missing or wrong */
export function meterAmount(from: number | null, to: number | null, satang: number): number | null {
  if (from === null || to === null || to < from) return null;
  return Math.floor(((to - from) * satang + 50) / 100);
}

export function isLate(bill: RentalBill, today = todayInThailand()): boolean {
  return (bill.status === 'waiting' || bill.status === 'rejected') && bill.due_on < today;
}

export function billStatus(bill: RentalBill, dict: Dictionary, today?: string): { label: string; badge: string } {
  if (isLate(bill, today)) return { label: dict.rentalBillLate, badge: 'badge-sold' };
  switch (bill.status) {
    case 'draft':
      return { label: dict.rentalBillDraft, badge: 'badge-negotiating' };
    case 'waiting':
      return { label: dict.rentalBillWaiting, badge: 'badge-type' };
    case 'checking':
      return { label: dict.rentalBillChecking, badge: 'badge-negotiating' };
    case 'rejected':
      return { label: dict.rentalBillRejected, badge: 'badge-sold' };
    case 'paid':
      return { label: dict.rentalBillPaid, badge: 'badge-ready' };
    default:
      return { label: dict.rentalBillCancelled, badge: 'badge-private' };
  }
}

export function repairStatus(repair: RentalRepair, dict: Dictionary): { label: string; badge: string } {
  switch (repair.status) {
    case 'new':
      return { label: dict.rentalRepairNew, badge: 'badge-negotiating' };
    case 'planned':
      return { label: dict.rentalRepairPlanned, badge: 'badge-type' };
    case 'done':
      return { label: dict.rentalRepairDone, badge: 'badge-ready' };
    default:
      return { label: dict.rentalBillCancelled, badge: 'badge-private' };
  }
}
