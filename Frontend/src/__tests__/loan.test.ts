import { describe, expect, it } from 'vitest';
import { calculateMortgage } from '@/lib/loan';
import {
  calculateAffordability,
  calculateLandTransferFees,
  calculateRentalYield,
} from '@/lib/financial';
import { buildQrSvgPath, encodeQrMatrix } from '@/lib/qr-svg';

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

describe('v2.5 financial suite & QR encoder', () => {
  it('computes DSR affordability correctly', () => {
    const res = calculateAffordability({
      monthlyIncome: 100_000,
      monthlyDebt: 10_000,
      dsrPercent: 40,
      interestRatePercent: 5,
      years: 30,
      downPaymentPercent: 15,
    });
    expect(res.availableDebtCapacity).toBe(40_000);
    expect(res.maxMonthlyPayment).toBe(30_000);
    expect(res.maxLoanAmount).toBeGreaterThan(5_000_000);
    expect(res.maxPropertyPrice).toBeGreaterThan(res.maxLoanAmount);
  });

  it('applies Gov stimulus 0.01% under 7M cap and standard rates over 7M', () => {
    const stim = calculateLandTransferFees({
      salePrice: 5_000_000,
      appraisedValue: 5_000_000,
      loanAmount: 4_000_000,
      useStampDuty: false,
      useGovStimulus: true,
      splitTransferHalf: true,
    });
    expect(stim.stimulusApplied).toBe(true);
    expect(stim.transferFeeTotal).toBe(500);
    expect(stim.mortgageFee).toBe(400);
    expect(stim.specificBusinessTax).toBe(165_000);
    expect(stim.stampDuty).toBe(0);

    const std = calculateLandTransferFees({
      salePrice: 10_000_000,
      appraisedValue: 10_000_000,
      loanAmount: 8_000_000,
      useStampDuty: true,
      useGovStimulus: true,
      splitTransferHalf: true,
    });
    expect(std.stimulusApplied).toBe(false);
    expect(std.transferFeeTotal).toBe(200_000);
    expect(std.mortgageFee).toBe(80_000);
    expect(std.stampDuty).toBe(50_000);
    expect(std.specificBusinessTax).toBe(0);
  });

  it('computes rental yield ROI and cash flow', () => {
    const roi = calculateRentalYield({
      propertyPrice: 4_000_000,
      monthlyRent: 25_000,
      annualCommonFee: 24_000,
      annualMaintenanceAndTax: 12_000,
      vacancyRatePercent: 0,
      downPaymentPercent: 20,
      interestRatePercent: 3.5,
      years: 30,
    });
    expect(roi.grossAnnualRent).toBe(300_000);
    expect(roi.grossYieldPercent).toBeCloseTo(7.5, 2);
    expect(roi.netOperatingIncome).toBe(264_000);
    expect(roi.netYieldPercent).toBeCloseTo(6.6, 2);
    expect(roi.paybackYears).toBeCloseTo(15.2, 1);
  });

  it('encodes valid ISO/IEC 18004 QR matrix with exact format info bit ordering', () => {
    const matrix = encodeQrMatrix('https://bf.test');
    const size = matrix.length;
    expect(size).toBe(21);
    // Top-left finder corners
    expect(matrix[0][0]).toBe(true);
    expect(matrix[0][6]).toBe(true);
    expect(matrix[6][0]).toBe(true);
    expect(matrix[1][1]).toBe(false);
    expect(matrix[3][3]).toBe(true);
    // Dark module
    expect(matrix[size - 8][8]).toBe(true);
    // Format info 0x77c4 (ECC L, Mask 0): bit 0 = 0, bit 14 = 1
    expect(matrix[0][8]).toBe(false);
    expect(matrix[8][size - 1]).toBe(false);
    expect(matrix[8][0]).toBe(true);
    expect(matrix[size - 1][8]).toBe(true);
    const svg = buildQrSvgPath(matrix, 2);
    expect(svg.viewSize).toBe(25);
    expect(svg.path.startsWith('M')).toBe(true);
  });
});
