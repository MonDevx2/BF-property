import { describe, expect, it } from 'vitest';
import {
  DEFAULT_EXCHANGE_RATES,
  convertPrice,
  formatPrice,
  formatPriceCompact,
  formatRatePill,
} from '@/lib/currency';

describe('currency utilities', () => {
  it('converts THB to USD and CNY with default or live rates', () => {
    expect(convertPrice(1_000_000, 'THB')).toBe(1_000_000);
    expect(convertPrice(1_000_000, 'USD')).toBeCloseTo(29_400, 1);
    expect(convertPrice(1_000_000, 'CNY')).toBeCloseTo(206_000, 1);

    const liveRates = { THB: 1, USD: 0.03, CNY: 0.2 };
    expect(convertPrice(1_000_000, 'USD', liveRates)).toBeCloseTo(30_000, 1);
    expect(convertPrice(1_000_000, 'CNY', liveRates)).toBeCloseTo(200_000, 1);
  });

  it('guards against negative and non-finite inputs', () => {
    expect(convertPrice(-500, 'THB')).toBe(0);
    expect(convertPrice(Number.NaN, 'USD')).toBe(0);
  });

  it('formats with correct currency symbols and live rates', () => {
    expect(formatPrice(3_500_000, 'THB', 'th')).toBe('฿3,500,000');
    expect(formatPrice(1_000_000, 'USD', 'en', { THB: 1, USD: 0.029377, CNY: 0.19633 })).toBe('$29,377');
    expect(formatPrice(1_000_000, 'CNY', 'zh', { THB: 1, USD: 0.029377, CNY: 0.19633 })).toBe('¥196,330');
  });

  it('formats compact amounts cleanly', () => {
    expect(formatPriceCompact(4_500_000, 'THB')).toBe('฿4.50M');
    expect(formatPriceCompact(750_000, 'THB')).toBe('฿750K');
    expect(formatPriceCompact(500, 'THB')).toBe('฿500');
    expect(formatPriceCompact(2_000_000, 'USD', { THB: 1, USD: 0.03, CNY: 0.2 })).toBe('$60K');
  });

  it('formats live rate pills clearly', () => {
    const sample = {
      ...DEFAULT_EXCHANGE_RATES,
      is_live: true,
      thb_per_unit: { THB: 1, USD: 34.0495, CNY: 5.0814 },
    };
    expect(formatRatePill('USD', sample)).toBe('1 USD = ฿34.05');
    expect(formatRatePill('CNY', sample)).toBe('1 CNY = ฿5.08');
    expect(formatRatePill('THB', sample)).toBe('1 USD = ฿34.05');
  });
});
