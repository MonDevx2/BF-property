import { describe, expect, it } from 'vitest';
import { convertPrice, formatPrice, formatPriceCompact } from '@/lib/currency';

describe('currency utilities', () => {
  it('converts THB to USD and CNY accurately', () => {
    expect(convertPrice(1_000_000, 'THB')).toBe(1_000_000);
    expect(convertPrice(1_000_000, 'USD')).toBeCloseTo(29_000, 1);
    expect(convertPrice(1_000_000, 'CNY')).toBeCloseTo(210_000, 1);
  });

  it('guards against negative and non-finite inputs', () => {
    expect(convertPrice(-500, 'THB')).toBe(0);
    expect(convertPrice(Number.NaN, 'USD')).toBe(0);
  });

  it('formats with correct currency symbols', () => {
    expect(formatPrice(3_500_000, 'THB', 'th')).toBe('฿3,500,000');
    expect(formatPrice(1_000_000, 'USD', 'en')).toBe('$29,000');
    expect(formatPrice(1_000_000, 'CNY', 'zh')).toBe('¥210,000');
  });

  it('formats compact amounts cleanly', () => {
    expect(formatPriceCompact(4_500_000, 'THB')).toBe('฿4.50M');
    expect(formatPriceCompact(750_000, 'THB')).toBe('฿750K');
    expect(formatPriceCompact(500, 'THB')).toBe('฿500');
  });
});
