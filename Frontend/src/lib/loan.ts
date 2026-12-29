export interface MortgageInput {
  propertyPrice: number;
  downPaymentPercent: number;
  interestRatePercent: number;
  years: number;
}

export interface MortgageResult {
  downPayment: number;
  loanAmount: number;
  monthlyPayment: number;
  firstMonthInterest: number;
  firstMonthPrincipal: number;
  totalPayment: number;
  totalInterest: number;
}

/**
 * Computes standard fixed-rate amortizing mortgage payment using the PMT formula.
 */
export function calculateMortgage(input: MortgageInput): MortgageResult {
  const price = Math.max(0, Number.isFinite(input.propertyPrice) ? input.propertyPrice : 0);
  const downPct = Math.min(99, Math.max(0, Number.isFinite(input.downPaymentPercent) ? input.downPaymentPercent : 0));
  const annualRate = Math.max(0, Number.isFinite(input.interestRatePercent) ? input.interestRatePercent : 0);
  const years = Math.min(40, Math.max(1, Math.round(Number.isFinite(input.years) ? input.years : 30)));

  const downPayment = price * (downPct / 100);
  const loanAmount = Math.max(0, price - downPayment);
  const totalMonths = years * 12;
  const monthlyRate = annualRate / 100 / 12;

  if (loanAmount === 0) {
    return {
      downPayment,
      loanAmount: 0,
      monthlyPayment: 0,
      firstMonthInterest: 0,
      firstMonthPrincipal: 0,
      totalPayment: 0,
      totalInterest: 0,
    };
  }

  let monthlyPayment: number;
  if (monthlyRate === 0) {
    monthlyPayment = loanAmount / totalMonths;
  } else {
    const factor = Math.pow(1 + monthlyRate, totalMonths);
    monthlyPayment = (loanAmount * (monthlyRate * factor)) / (factor - 1);
  }

  const firstMonthInterest = loanAmount * monthlyRate;
  const firstMonthPrincipal = Math.max(0, monthlyPayment - firstMonthInterest);
  const totalPayment = monthlyPayment * totalMonths;
  const totalInterest = Math.max(0, totalPayment - loanAmount);

  return {
    downPayment,
    loanAmount,
    monthlyPayment,
    firstMonthInterest,
    firstMonthPrincipal,
    totalPayment,
    totalInterest,
  };
}
