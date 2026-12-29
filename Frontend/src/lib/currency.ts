import type { CurrencyCode, ExchangeRates, Locale } from './types';

export const DEFAULT_CURRENCY_RATES: Record<CurrencyCode, number> = {
  THB: 1,
  USD: 0.0294,
  CNY: 0.206,
};

export const CURRENCY_RATES: Record<CurrencyCode, number> = {
  ...DEFAULT_CURRENCY_RATES,
};

export const DEFAULT_EXCHANGE_RATES: ExchangeRates = {
  base: 'THB',
  rates: { ...DEFAULT_CURRENCY_RATES },
  thb_per_unit: {
    THB: 1,
    USD: 34.0136,
    CNY: 4.8544,
  },
  source: 'fallback',
  is_live: false,
  updated_at: '',
  ttl_seconds: 600,
};

export const CURRENCY_SYMBOLS: Record<CurrencyCode, string> = {
  THB: '฿',
  USD: '$',
  CNY: '¥',
};

export function convertPrice(
  thbAmount: number,
  currency: CurrencyCode,
  rates: Record<CurrencyCode, number> = CURRENCY_RATES
): number {
  if (!Number.isFinite(thbAmount) || thbAmount < 0) return 0;
  const rate = rates[currency] ?? CURRENCY_RATES[currency] ?? 1;
  return thbAmount * rate;
}

export function formatPrice(
  thbAmount: number,
  currency: CurrencyCode = 'THB',
  locale: Locale = 'th',
  rates: Record<CurrencyCode, number> = CURRENCY_RATES
): string {
  const converted = convertPrice(thbAmount, currency, rates);
  const loc = locale === 'th' ? 'th-TH' : locale === 'zh' ? 'zh-CN' : 'en-US';
  const rounded = Math.round(converted);
  const formatted = new Intl.NumberFormat(loc, {
    maximumFractionDigits: 0,
  }).format(rounded);
  return `${CURRENCY_SYMBOLS[currency]}${formatted}`;
}

export function formatPriceCompact(
  thbAmount: number,
  currency: CurrencyCode = 'THB',
  rates: Record<CurrencyCode, number> = CURRENCY_RATES
): string {
  const converted = convertPrice(thbAmount, currency, rates);
  const sym = CURRENCY_SYMBOLS[currency];
  if (converted >= 1_000_000) {
    return `${sym}${(converted / 1_000_000).toFixed(2)}M`;
  }
  if (converted >= 1_000) {
    return `${sym}${(converted / 1_000).toFixed(0)}K`;
  }
  return `${sym}${Math.round(converted)}`;
}

export function formatRatePill(
  currency: CurrencyCode,
  exchangeRates: ExchangeRates
): string {
  if (currency === 'THB') {
    const usdThb = exchangeRates.thb_per_unit?.USD;
    if (usdThb && Number.isFinite(usdThb)) {
      return `1 USD = ฿${usdThb.toFixed(2)}`;
    }
    return 'THB';
  }
  const perUnit =
    exchangeRates.thb_per_unit?.[currency] ??
    (exchangeRates.rates?.[currency] > 0 ? 1 / exchangeRates.rates[currency] : 0);
  if (!perUnit || !Number.isFinite(perUnit)) return currency;
  return `1 ${currency} = ฿${perUnit.toFixed(2)}`;
}
