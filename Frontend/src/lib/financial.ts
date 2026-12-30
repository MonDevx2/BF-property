import { calculateMortgage } from './loan';

export interface AffordabilityInput {
  monthlyIncome: number;
  monthlyDebt: number;
  dsrPercent?: number; // default 40%
  interestRatePercent: number;
  years: number;
  downPaymentPercent?: number; // default 15%
}

export interface AffordabilityResult {
  maxMonthlyPayment: number;
  availableDebtCapacity: number;
  maxLoanAmount: number;
  maxPropertyPrice: number;
  dsrUsedPercent: number;
}

/**
 * Calculates maximum affordable mortgage and property price based on Thai bank DSR (Debt Service Ratio).
 * Most Thai banks cap total monthly debt obligations at ~40% of gross monthly income.
 */
export function calculateAffordability(input: AffordabilityInput): AffordabilityResult {
  const income = Math.max(0, Number.isFinite(input.monthlyIncome) ? input.monthlyIncome : 0);
  const debt = Math.max(0, Number.isFinite(input.monthlyDebt) ? input.monthlyDebt : 0);
  const dsr = Math.min(80, Math.max(10, Number.isFinite(input.dsrPercent ?? 40) ? (input.dsrPercent ?? 40) : 40));
  const rate = Math.max(0, Number.isFinite(input.interestRatePercent) ? input.interestRatePercent : 0);
  const years = Math.max(1, Math.min(40, Math.round(Number.isFinite(input.years) ? input.years : 30)));
  const downPct = Math.min(80, Math.max(0, Number.isFinite(input.downPaymentPercent ?? 15) ? (input.downPaymentPercent ?? 15) : 15));

  const maxTotalDebt = income * (dsr / 100);
  const maxMonthlyPayment = Math.max(0, maxTotalDebt - debt);
  const months = years * 12;
  const monthlyRate = rate / 100 / 12;

  let maxLoanAmount = 0;
  if (maxMonthlyPayment > 0) {
    if (monthlyRate === 0) {
      maxLoanAmount = maxMonthlyPayment * months;
    } else {
      const factor = Math.pow(1 + monthlyRate, months);
      maxLoanAmount = maxMonthlyPayment * ((factor - 1) / (monthlyRate * factor));
    }
  }

  const loanRatio = Math.max(0.2, 1 - downPct / 100);
  const maxPropertyPrice = maxLoanAmount / loanRatio;
  const dsrUsedPercent = income > 0 ? Math.min(100, ((debt + maxMonthlyPayment) / income) * 100) : 0;

  return {
    maxMonthlyPayment: Math.round(maxMonthlyPayment),
    availableDebtCapacity: Math.round(maxTotalDebt),
    maxLoanAmount: Math.round(maxLoanAmount),
    maxPropertyPrice: Math.round(maxPropertyPrice),
    dsrUsedPercent: Math.round(dsrUsedPercent * 10) / 10,
  };
}

export interface LandTransferFeeInput {
  salePrice: number;
  appraisedValue: number;
  loanAmount?: number;
  useStampDuty: boolean; // true = Stamp Duty 0.5% (held >= 5 yrs or name in house reg >= 1 yr); false = SBT 3.3%
  useGovStimulus: boolean; // Thai Gov stimulus 0.01% transfer & mortgage fee (cap <= 7,000,000 THB)
  splitTransferHalf: boolean; // buyer pays 50% of transfer fee
}

export interface LandTransferFeeResult {
  transferFeeTotal: number;
  transferFeeBuyer: number;
  transferFeeSeller: number;
  mortgageFee: number;
  stampDuty: number;
  specificBusinessTax: number;
  buyerTotal: number;
  sellerTaxAndFeeTotal: number;
  grandTotal: number;
  stimulusApplied: boolean;
}

/**
 * Estimates Thai Land Department transfer fees & taxes.
 * - Standard transfer fee: 2% of appraised value
 * - Standard mortgage registration fee: 1% of loan amount (max 200,000 THB)
 * - Gov stimulus (when sale price & appraised value <= 7,000,000 THB): 0.01% transfer & 0.01% mortgage fee
 * - Seller tax: either Specific Business Tax (SBT) 3.3% OR Stamp Duty 0.5% (mutually exclusive)
 */
export function calculateLandTransferFees(input: LandTransferFeeInput): LandTransferFeeResult {
  const salePrice = Math.max(0, Number.isFinite(input.salePrice) ? input.salePrice : 0);
  const appraised = Math.max(0, Number.isFinite(input.appraisedValue) ? input.appraisedValue : salePrice);
  const loanAmount = Math.max(0, Number.isFinite(input.loanAmount ?? 0) ? (input.loanAmount ?? 0) : 0);
  const taxBase = Math.max(salePrice, appraised);

  const stimulusApplied =
    Boolean(input.useGovStimulus) && salePrice <= 7_000_000 && appraised <= 7_000_000 && salePrice > 0;

  const transferRate = stimulusApplied ? 0.0001 : 0.02;
  const mortgageRate = stimulusApplied ? 0.0001 : 0.01;

  const transferFeeTotal = Math.round(appraised * transferRate);
  const transferFeeBuyer = input.splitTransferHalf ? Math.round(transferFeeTotal / 2) : transferFeeTotal;
  const transferFeeSeller = transferFeeTotal - transferFeeBuyer;

  const rawMortgageFee = Math.round(loanAmount * mortgageRate);
  const mortgageFee = stimulusApplied ? rawMortgageFee : Math.min(200_000, rawMortgageFee);

  const specificBusinessTax = input.useStampDuty ? 0 : Math.round(taxBase * 0.033);
  const stampDuty = input.useStampDuty ? Math.round(taxBase * 0.005) : 0;

  const buyerTotal = transferFeeBuyer + mortgageFee;
  const sellerTaxAndFeeTotal = transferFeeSeller + specificBusinessTax + stampDuty;

  return {
    transferFeeTotal,
    transferFeeBuyer,
    transferFeeSeller,
    mortgageFee,
    stampDuty,
    specificBusinessTax,
    buyerTotal,
    sellerTaxAndFeeTotal,
    grandTotal: buyerTotal + sellerTaxAndFeeTotal,
    stimulusApplied,
  };
}

export interface RentalYieldInput {
  propertyPrice: number;
  monthlyRent: number;
  annualCommonFee: number;
  annualMaintenanceAndTax: number;
  vacancyRatePercent: number; // 0..50
  downPaymentPercent: number;
  interestRatePercent: number;
  years: number;
}

export interface RentalYieldResult {
  grossAnnualRent: number;
  effectiveAnnualRent: number;
  annualExpenses: number;
  netOperatingIncome: number;
  grossYieldPercent: number;
  netYieldPercent: number;
  monthlyCashFlow: number;
  annualCashFlow: number;
  cashInvested: number;
  cashOnCashPercent: number;
  paybackYears: number | null;
}

export function calculateRentalYield(input: RentalYieldInput): RentalYieldResult {
  const price = Math.max(0, Number.isFinite(input.propertyPrice) ? input.propertyPrice : 0);
  const monthlyRent = Math.max(0, Number.isFinite(input.monthlyRent) ? input.monthlyRent : 0);
  const commonFee = Math.max(0, Number.isFinite(input.annualCommonFee) ? input.annualCommonFee : 0);
  const maint = Math.max(0, Number.isFinite(input.annualMaintenanceAndTax) ? input.annualMaintenanceAndTax : 0);
  const vacancy = Math.min(50, Math.max(0, Number.isFinite(input.vacancyRatePercent) ? input.vacancyRatePercent : 0));

  const grossAnnualRent = monthlyRent * 12;
  const effectiveAnnualRent = grossAnnualRent * (1 - vacancy / 100);
  const annualExpenses = commonFee + maint;
  const netOperatingIncome = effectiveAnnualRent - annualExpenses;

  const grossYieldPercent = price > 0 ? (grossAnnualRent / price) * 100 : 0;
  const netYieldPercent = price > 0 ? (netOperatingIncome / price) * 100 : 0;

  const mort = calculateMortgage({
    propertyPrice: price,
    downPaymentPercent: input.downPaymentPercent,
    interestRatePercent: input.interestRatePercent,
    years: input.years,
  });

  const monthlyCashFlow = netOperatingIncome / 12 - mort.monthlyPayment;
  const annualCashFlow = monthlyCashFlow * 12;
  const cashInvested = Math.max(0, mort.downPayment);
  const cashOnCashPercent = cashInvested > 0 ? (annualCashFlow / cashInvested) * 100 : 0;
  const paybackYears = netOperatingIncome > 0 && price > 0 ? price / netOperatingIncome : null;

  return {
    grossAnnualRent: Math.round(grossAnnualRent),
    effectiveAnnualRent: Math.round(effectiveAnnualRent),
    annualExpenses: Math.round(annualExpenses),
    netOperatingIncome: Math.round(netOperatingIncome),
    grossYieldPercent: Math.round(grossYieldPercent * 100) / 100,
    netYieldPercent: Math.round(netYieldPercent * 100) / 100,
    monthlyCashFlow: Math.round(monthlyCashFlow),
    annualCashFlow: Math.round(annualCashFlow),
    cashInvested: Math.round(cashInvested),
    cashOnCashPercent: Math.round(cashOnCashPercent * 100) / 100,
    paybackYears: paybackYears !== null ? Math.round(paybackYears * 10) / 10 : null,
  };
}
