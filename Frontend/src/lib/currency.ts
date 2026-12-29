import type { CurrencyCode, Locale } from './types';

export const CURRENCY_RATES: Record<CurrencyCode, number> = {
  THB: 1,
  USD: 0.029,
  CNY: 0.21,
};

export const CURRENCY_SYMBOLS: Record<CurrencyCode, string> = {
  THB: '฿',
  USD: '$',
  CNY: '¥',
};

export function convertPrice(thbAmount: number, currency: CurrencyCode): number {
  if (!Number.isFinite(thbAmount) || thbAmount < 0) return 0;
  const rate = CURRENCY_RATES[currency] ?? 1;
  return thbAmount * rate;
}

export function formatPrice(
  thbAmount: number,
  currency: CurrencyCode = 'THB',
  locale: Locale = 'th'
): string {
  const converted = convertPrice(thbAmount, currency);
  const loc = locale === 'th' ? 'th-TH' : locale === 'zh' ? 'zh-CN' : 'en-US';
  const rounded = currency === 'THB' ? Math.round(converted) : Math.round(converted);
  const formatted = new Intl.NumberFormat(loc, {
    maximumFractionDigits: 0,
  }).format(rounded);
  return `${CURRENCY_SYMBOLS[currency]}${formatted}`;
}

export function formatPriceCompact(
  thbAmount: number,
  currency: CurrencyCode = 'THB'
): string {
  const converted = convertPrice(thbAmount, currency);
  const sym = CURRENCY_SYMBOLS[currency];
  if (converted >= 1_000_000) {
    return `${sym}${(converted / 1_000_000).toFixed(2)}M`;
  }
  if (converted >= 1_000) {
    return `${sym}${(converted / 1_000).toFixed(0)}K`;
  }
  return `${sym}${Math.round(converted)}`;
}
