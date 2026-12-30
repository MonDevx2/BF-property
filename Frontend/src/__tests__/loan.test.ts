import { describe, expect, it } from 'vitest';
import { calculateMortgage } from '@/lib/loan';

describe('calculateMortgage', () => {
  it('computes accurate PMT monthly payment and breakdown', () => {
    const res = calculateMortgage({
      propertyPrice: 3_000_000,
      downPaymentPercent: 20,
      interestRatePercent: 6,
      years: 30,
    });
    expect(res.downPayment).toBe(600_000);
    expect(res.loanAmount).toBe(2_400_000);
    // Standard 2.4M @ 6% for 30y = ~14,389.21
    expect(res.monthlyPayment).toBeCloseTo(14_389.21, 0);
    expect(res.firstMonthInterest).toBeCloseTo(12_000, 0);
    expect(res.firstMonthPrincipal + res.firstMonthInterest).toBeCloseTo(res.monthlyPayment, 2);
    expect(res.totalInterest).toBeGreaterThan(0);
  });

  it('handles 0% interest rate without division by zero', () => {
    const res = calculateMortgage({
      propertyPrice: 1_200_000,
      downPaymentPercent: 0,
      interestRatePercent: 0,
      years: 10,
    });
    expect(res.monthlyPayment).toBeCloseTo(10_000, 2);
    expect(res.totalInterest).toBe(0);
  });

  it('handles 0 property price cleanly', () => {
    const res = calculateMortgage({
      propertyPrice: 0,
      downPaymentPercent: 10,
      interestRatePercent: 5,
      years: 20,
    });
    expect(res.loanAmount).toBe(0);
    expect(res.monthlyPayment).toBe(0);
  });
});
