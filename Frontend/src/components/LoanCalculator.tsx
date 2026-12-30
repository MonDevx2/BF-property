'use client';

import React, { useEffect, useMemo, useState } from 'react';
import Link from 'next/link';
import { Calculator, ChevronDown, ChevronUp, Landmark, Percent, Search, TrendingUp, Wallet } from 'lucide-react';
import type { ApiResponse, BankInterestRate } from '@/lib/types';
import { apiProxy } from '@/lib/api-client';
import { calculateMortgage } from '@/lib/loan';
import {
  calculateAffordability,
  calculateLandTransferFees,
  calculateRentalYield,
} from '@/lib/financial';
import { formatPrice } from '@/lib/currency';
import { useApp } from './AppShell';
import styles from './LoanCalculator.module.css';

const TERM_PRESETS = [15, 20, 25, 30];

export type FinancialTab = 'mortgage' | 'affordability' | 'transfer' | 'yield';

export function LoanCalculator({
  defaultPrice,
  initialBankRates,
  defaultTab = 'mortgage',
}: {
  defaultPrice: number;
  initialBankRates?: BankInterestRate[];
  defaultTab?: FinancialTab;
}) {
  const { dict, currency, locale, exchangeRates } = useApp();
  const [activeTab, setActiveTab] = useState<FinancialTab>(defaultTab);
  const [bankRates, setBankRates] = useState<BankInterestRate[]>(initialBankRates ?? []);
  const [selectedBankCode, setSelectedBankCode] = useState<string>(
    initialBankRates?.length ? initialBankRates[0].code : 'CUSTOM'
  );
  const [rateMode, setRateMode] = useState<'promo' | 'effective'>('promo');
  const [showCompare, setShowCompare] = useState(false);

  const [price, setPrice] = useState(defaultPrice > 0 ? defaultPrice : 3_000_000);
  const [downPct, setDownPct] = useState(15);
  const [rate, setRate] = useState(
    initialBankRates?.length ? initialBankRates[0].promo_rate_3y : 5.5
  );
  const [years, setYears] = useState(30);

  // DSR / Affordability state
  const [monthlyIncome, setMonthlyIncome] = useState(85_000);
  const [monthlyDebt, setMonthlyDebt] = useState(10_000);
  const [dsrLimit, setDsrLimit] = useState(40);

  // Land Department Transfer Fees state
  const [appraisedValue, setAppraisedValue] = useState(defaultPrice > 0 ? defaultPrice : 3_000_000);
  const [useStampDuty, setUseStampDuty] = useState(false);
  const [useGovStimulus, setUseGovStimulus] = useState(true);
  const [splitHalf, setSplitHalf] = useState(true);

  // Rental Yield & ROI state
  const [monthlyRent, setMonthlyRent] = useState(
    Math.max(8_000, Math.round(((defaultPrice > 0 ? defaultPrice : 3_000_000) * 0.005) / 500) * 500)
  );
  const [annualCommonFee, setAnnualCommonFee] = useState(24_000);
  const [annualMaintTax, setAnnualMaintTax] = useState(12_000);
  const [vacancyRate, setVacancyRate] = useState(8);

  useEffect(() => {
    if (initialBankRates !== undefined) {
      setBankRates(initialBankRates);
      return;
    }
    let cancelled = false;
    apiProxy<ApiResponse<BankInterestRate[]>>('reference/bank-rates')
      .then((res) => {
        if (!cancelled && Array.isArray(res?.data)) {
          setBankRates(res.data);
        }
      })
      .catch(() => undefined);
    return () => {
      cancelled = true;
    };
  }, [initialBankRates]);

  const activeBank = useMemo(
    () => bankRates.find((b) => b.code === selectedBankCode) ?? null,
    [bankRates, selectedBankCode]
  );

  const selectBank = (bank: BankInterestRate, mode: 'promo' | 'effective' = rateMode) => {
    setSelectedBankCode(bank.code);
    setRateMode(mode);
    setRate(mode === 'promo' ? bank.promo_rate_3y : bank.effective_rate);
    if (years > bank.max_term_years) {
      setYears(bank.max_term_years);
    }
  };

  const selectRateMode = (mode: 'promo' | 'effective') => {
    setRateMode(mode);
    if (activeBank) {
      setRate(mode === 'promo' ? activeBank.promo_rate_3y : activeBank.effective_rate);
    }
  };

  const result = useMemo(
    () =>
      calculateMortgage({
        propertyPrice: price,
        downPaymentPercent: downPct,
        interestRatePercent: rate,
        years,
      }),
    [price, downPct, rate, years]
  );

  const affordability = useMemo(
    () =>
      calculateAffordability({
        monthlyIncome,
        monthlyDebt,
        dsrPercent: dsrLimit,
        interestRatePercent: rate,
        years,
        downPaymentPercent: downPct,
      }),
    [monthlyIncome, monthlyDebt, dsrLimit, rate, years, downPct]
  );

  const transferFees = useMemo(
    () =>
      calculateLandTransferFees({
        salePrice: price,
        appraisedValue,
        loanAmount: result.loanAmount,
        useStampDuty,
        useGovStimulus,
        splitTransferHalf: splitHalf,
      }),
    [price, appraisedValue, result.loanAmount, useStampDuty, useGovStimulus, splitHalf]
  );

  const rentalYield = useMemo(
    () =>
      calculateRentalYield({
        propertyPrice: price,
        monthlyRent,
        annualCommonFee,
        annualMaintenanceAndTax: annualMaintTax,
        vacancyRatePercent: vacancyRate,
        downPaymentPercent: downPct,
        interestRatePercent: rate,
        years,
      }),
    [price, monthlyRent, annualCommonFee, annualMaintTax, vacancyRate, downPct, rate, years]
  );

  const bankComparisons = useMemo(() => {
    if (!bankRates.length) return [];
    const rows = bankRates.map((bank) => {
      const effectiveRate = rateMode === 'promo' ? bank.promo_rate_3y : bank.effective_rate;
      const calc = calculateMortgage({
        propertyPrice: price,
        downPaymentPercent: downPct,
        interestRatePercent: effectiveRate,
        years: Math.min(years, bank.max_term_years),
      });
      return { bank, appliedRate: effectiveRate, monthly: calc.monthlyPayment, totalInterest: calc.totalInterest };
    });
    return rows.sort((a, b) => a.monthly - b.monthly);
  }, [bankRates, price, downPct, years, rateMode]);

  const totalCost = Math.max(1, result.loanAmount + result.totalInterest);
  const principalPct = Math.round((result.loanAmount / totalCost) * 100);
  const interestPct = 100 - principalPct;

  const localizedName = (b: BankInterestRate) => (locale === 'th' ? b.name_th : b.name_en);
  const localizedNote = (b: BankInterestRate) => (locale === 'th' ? b.note_th : b.note_en);

  return (
    <section className={`card ${styles.wrapper}`} aria-label={dict.loanTitle}>
      <div className={styles.titleRow}>
        <span className={styles.iconWrap}>
          <Calculator size={19} />
        </span>
        <div>
          <h3>{dict.loanTitle}</h3>
          <p>{dict.loanSubtitle}</p>
        </div>
      </div>

      <div
        role="tablist"
        aria-label={dict.navFinancialTools}
        style={{ display: 'flex', gap: '0.45rem', flexWrap: 'wrap', marginBottom: '0.5rem' }}
      >
        {(
          [
            { key: 'mortgage', label: dict.finTabMortgage, icon: Calculator },
            { key: 'affordability', label: dict.finTabAffordability, icon: Wallet },
            { key: 'transfer', label: dict.finTabTransfer, icon: Percent },
            { key: 'yield', label: dict.finTabYield, icon: TrendingUp },
          ] as const
        ).map(({ key, label, icon: Icon }) => (
          <button
            key={key}
            type="button"
            role="tab"
            aria-selected={activeTab === key}
            data-testid={`fin-tab-${key}`}
            className={`btn btn-sm ${activeTab === key ? 'btn-primary' : 'btn-secondary'}`}
            onClick={() => setActiveTab(key)}
          >
            <Icon size={14} />
            <span>{label}</span>
          </button>
        ))}
      </div>

      {bankRates.length > 0 && (activeTab === 'mortgage' || activeTab === 'affordability' || activeTab === 'yield') ? (
        <div className={styles.bankSection} data-testid="bank-rate-selector">
          <div className={styles.bankHeader}>
            <span className={styles.bankTitle}>
              <Landmark size={15} color="var(--primary)" /> {dict.bankSelectorTitle}
            </span>
            <div className={styles.modeToggle}>
              <button
                type="button"
                className={`btn btn-sm ${rateMode === 'promo' ? 'btn-primary' : 'btn-secondary'}`}
                onClick={() => selectRateMode('promo')}
              >
                {dict.bankPromo3yLabel}
              </button>
              <button
                type="button"
                className={`btn btn-sm ${rateMode === 'effective' ? 'btn-primary' : 'btn-secondary'}`}
                onClick={() => selectRateMode('effective')}
              >
                {dict.bankEffectiveLabel}
              </button>
            </div>
          </div>

          <div className={styles.bankGrid}>
            {bankRates.map((bank) => {
              const displayedRate = rateMode === 'promo' ? bank.promo_rate_3y : bank.effective_rate;
              const isSelected = selectedBankCode === bank.code;
              return (
                <button
                  key={bank.id}
                  type="button"
                  className={`${styles.bankChip} ${isSelected ? styles.bankChipActive : ''}`}
                  onClick={() => selectBank(bank)}
                  title={localizedName(bank)}
                  data-testid={`bank-chip-${bank.code}`}
                >
                  <span className={styles.bankChipTop}>
                    <span className={styles.bankDot} style={{ backgroundColor: bank.brand_color }} />
                    <span>{bank.code}</span>
                  </span>
                  <span className={styles.bankChipRate}>{displayedRate.toFixed(2)}%</span>
                </button>
              );
            })}
            <button
              type="button"
              className={`${styles.bankChip} ${selectedBankCode === 'CUSTOM' ? styles.bankChipActive : ''}`}
              onClick={() => setSelectedBankCode('CUSTOM')}
            >
              <span className={styles.bankChipTop}>{dict.bankCustomOption}</span>
              <span className={styles.bankChipRate}>{rate.toFixed(2)}%</span>
            </button>
          </div>

          {activeBank ? (
            <div className={styles.bankInfoBox}>
              <div className={styles.bankInfoTop}>
                <strong style={{ display: 'inline-flex', alignItems: 'center', gap: 6 }}>
                  <span className={styles.bankDot} style={{ backgroundColor: activeBank.brand_color }} />
                  {localizedName(activeBank)}
                </strong>
                <span style={{ color: 'var(--text-muted)' }}>
                  {dict.bankMrrLabel} {activeBank.mrr_rate.toFixed(3)}% · {dict.bankMaxLtvLabel}{' '}
                  {activeBank.max_ltv_percent}% · {dict.bankMaxTermLabel} {activeBank.max_term_years}{' '}
                  {dict.bankYearsSuffix}
                </span>
              </div>
              {localizedNote(activeBank) ? (
                <span style={{ color: 'var(--text-subtle)' }}>{localizedNote(activeBank)}</span>
              ) : null}
              {downPct < Math.max(0, 100 - activeBank.max_ltv_percent) ? (
                <span style={{ color: '#d97706', fontWeight: 600 }}>
                  {dict.bankMinDownHint}: {Math.max(0, 100 - activeBank.max_ltv_percent)}%
                </span>
              ) : null}
            </div>
          ) : null}
        </div>
      ) : null}

      {activeTab === 'mortgage' ? (
        <>
          <div className={styles.inputs}>
            <label className="field">
              <span className="field-label">{dict.loanPrice}</span>
              <input
                type="number"
                min={0}
                step={100000}
                className="input"
                value={price}
                onChange={(e) => {
                  const val = Math.max(0, Number(e.target.value) || 0);
                  setPrice(val);
                  setAppraisedValue(val);
                }}
              />
            </label>

            <div className="field">
              <span className="field-label">{dict.loanPresets}</span>
              <div className={styles.presets}>
                {TERM_PRESETS.map((yr) => (
                  <button
                    key={yr}
                    type="button"
                    className={`${styles.presetBtn} ${years === yr ? styles.presetActive : ''}`}
                    onClick={() => setYears(yr)}
                  >
                    {yr}
                  </button>
                ))}
              </div>
            </div>

            <label className="field">
              <span className="field-label">
                {dict.loanDownPayment}: <strong>{downPct}%</strong>
              </span>
              <input
                type="range"
                className={styles.slider}
                min={0}
                max={80}
                step={1}
                value={downPct}
                onChange={(e) => setDownPct(Number(e.target.value))}
              />
            </label>

            <label className="field">
              <span className="field-label">
                {dict.loanInterestRate}: <strong>{rate.toFixed(2)}%</strong>
              </span>
              <input
                type="range"
                className={styles.slider}
                min={0}
                max={15}
                step={0.05}
                value={rate}
                onChange={(e) => {
                  setSelectedBankCode('CUSTOM');
                  setRate(Number(e.target.value));
                }}
              />
            </label>

            <label className={`field ${styles.fullSpan}`}>
              <span className="field-label">
                {dict.loanYears}: <strong>{years}</strong>
              </span>
              <input
                type="range"
                className={styles.slider}
                min={1}
                max={40}
                step={1}
                value={years}
                onChange={(e) => setYears(Number(e.target.value))}
              />
            </label>
          </div>

          <div className={styles.highlight}>
            <span>{dict.loanMonthlyPayment}</span>
            <strong data-testid="monthly-payment">
              {formatPrice(result.monthlyPayment, currency, locale, exchangeRates.rates)}
            </strong>
          </div>

          <div className={styles.ratioBlock}>
            <div className={styles.ratioLabels}>
              <span>
                <i className={styles.dotPrincipal} /> {dict.principalShare} ({principalPct}%)
              </span>
              <span>
                <i className={styles.dotInterest} /> {dict.interestShare} ({interestPct}%)
              </span>
            </div>
            <div className={styles.ratioBar} role="img" aria-label={`${principalPct}% principal, ${interestPct}% interest`}>
              <div className={styles.barPrincipal} style={{ width: `${principalPct}%` }} />
              <div className={styles.barInterest} style={{ width: `${interestPct}%` }} />
            </div>
          </div>

          <div className={styles.breakdown}>
            <div>
              <span>{dict.loanDownAmount}</span>
              <strong>{formatPrice(result.downPayment, currency, locale, exchangeRates.rates)}</strong>
            </div>
            <div>
              <span>{dict.loanAmount}</span>
              <strong>{formatPrice(result.loanAmount, currency, locale, exchangeRates.rates)}</strong>
            </div>
            <div>
              <span>{dict.loanFirstPrincipal}</span>
              <strong>{formatPrice(result.firstMonthPrincipal, currency, locale, exchangeRates.rates)}</strong>
            </div>
            <div>
              <span>{dict.loanFirstInterest}</span>
              <strong>{formatPrice(result.firstMonthInterest, currency, locale, exchangeRates.rates)}</strong>
            </div>
            <div>
              <span>{dict.loanTotalInterest}</span>
              <strong>{formatPrice(result.totalInterest, currency, locale, exchangeRates.rates)}</strong>
            </div>
          </div>

          {bankComparisons.length > 0 ? (
            <div className={styles.compareWrap}>
              <button
                type="button"
                className={styles.compareToggle}
                onClick={() => setShowCompare((v) => !v)}
                aria-expanded={showCompare}
              >
                <span>
                  {dict.bankCompareToggle} ({bankComparisons.length})
                </span>
                {showCompare ? <ChevronUp size={16} /> : <ChevronDown size={16} />}
              </button>
              {showCompare ? (
                <div className={styles.compareTableWrap}>
                  <table className={styles.compareTable}>
                    <thead>
                      <tr>
                        <th>{dict.adminBankCode}</th>
                        <th>{rateMode === 'promo' ? dict.bankPromo3yLabel : dict.bankEffectiveLabel}</th>
                        <th>{dict.bankMrrLabel}</th>
                        <th>{dict.loanMonthlyPayment}</th>
                        <th>{dict.loanTotalInterest}</th>
                      </tr>
                    </thead>
                    <tbody>
                      {bankComparisons.map((row, idx) => (
                        <tr
                          key={row.bank.id}
                          className={`${styles.compareRowBtn} ${
                            selectedBankCode === row.bank.code ? styles.compareRowActive : ''
                          }`}
                          onClick={() => selectBank(row.bank)}
                        >
                          <td>
                            <span style={{ display: 'inline-flex', alignItems: 'center', gap: 6, fontWeight: 600 }}>
                              <span className={styles.bankDot} style={{ backgroundColor: row.bank.brand_color }} />
                              {localizedName(row.bank)}
                            </span>
                            {idx === 0 ? <span className={styles.lowestTag}>{dict.bankLowestBadge}</span> : null}
                          </td>
                          <td>{row.appliedRate.toFixed(2)}%</td>
                          <td>{row.bank.mrr_rate.toFixed(3)}%</td>
                          <td style={{ fontWeight: 700, color: 'var(--accent)' }}>
                            {formatPrice(row.monthly, currency, locale, exchangeRates.rates)}
                          </td>
                          <td>{formatPrice(row.totalInterest, currency, locale, exchangeRates.rates)}</td>
                        </tr>
                      ))}
                    </tbody>
                  </table>
                </div>
              ) : null}
            </div>
          ) : null}
        </>
      ) : null}

      {activeTab === 'affordability' ? (
        <div data-testid="fin-panel-affordability">
          <div className={styles.inputs}>
            <label className="field">
              <span className="field-label">{dict.finMonthlyIncome}</span>
              <input type="number" min={0} step={5000} className="input" value={monthlyIncome} onChange={(e) => setMonthlyIncome(Math.max(0, Number(e.target.value) || 0))} />
            </label>
            <label className="field">
              <span className="field-label">{dict.finMonthlyDebt}</span>
              <input type="number" min={0} step={1000} className="input" value={monthlyDebt} onChange={(e) => setMonthlyDebt(Math.max(0, Number(e.target.value) || 0))} />
            </label>
            <label className="field">
              <span className="field-label">{dict.finDsrLimit}: <strong>{dsrLimit}%</strong></span>
              <input type="range" className={styles.slider} min={20} max={70} step={5} value={dsrLimit} onChange={(e) => setDsrLimit(Number(e.target.value))} />
            </label>
            <label className="field">
              <span className="field-label">{dict.loanDownPayment}: <strong>{downPct}%</strong></span>
              <input type="range" className={styles.slider} min={0} max={60} step={1} value={downPct} onChange={(e) => setDownPct(Number(e.target.value))} />
            </label>
          </div>
          <div className={styles.highlight}>
            <span>{dict.finMaxPropertyPrice}</span>
            <strong data-testid="affordability-max-price">
              {formatPrice(affordability.maxPropertyPrice, currency, locale, exchangeRates.rates)}
            </strong>
          </div>
          <div className={styles.breakdown}>
            <div>
              <span>{dict.finMaxMonthlyPayment}</span>
              <strong>{formatPrice(affordability.maxMonthlyPayment, currency, locale, exchangeRates.rates)}</strong>
            </div>
            <div>
              <span>{dict.finMaxLoanAmount}</span>
              <strong>{formatPrice(affordability.maxLoanAmount, currency, locale, exchangeRates.rates)}</strong>
            </div>
            <div>
              <span>{dict.loanInterestRate}</span>
              <strong>{rate.toFixed(2)}% / {years}y</strong>
            </div>
          </div>
          {affordability.maxPropertyPrice > 0 ? (
            <div style={{ marginTop: '0.85rem' }}>
              <Link
                href={`/properties?listing_intent=sale&max_price=${affordability.maxPropertyPrice}`}
                className="btn btn-primary btn-sm"
              >
                <Search size={14} /> {dict.finSearchWithinBudget}
              </Link>
            </div>
          ) : null}
        </div>
      ) : null}

      {activeTab === 'transfer' ? (
        <div data-testid="fin-panel-transfer">
          <div className={styles.inputs}>
            <label className="field">
              <span className="field-label">{dict.finSalePrice}</span>
              <input type="number" min={0} step={100000} className="input" value={price} onChange={(e) => setPrice(Math.max(0, Number(e.target.value) || 0))} />
            </label>
            <label className="field">
              <span className="field-label">{dict.finAppraisedValue}</span>
              <input type="number" min={0} step={100000} className="input" value={appraisedValue} onChange={(e) => setAppraisedValue(Math.max(0, Number(e.target.value) || 0))} />
            </label>
            <label className="field" style={{ display: 'flex', gap: '0.5rem', alignItems: 'center', flexDirection: 'row' }}>
              <input type="checkbox" checked={useGovStimulus} onChange={(e) => setUseGovStimulus(e.target.checked)} />
              <span>{dict.finUseStimulus}</span>
            </label>
            <label className="field" style={{ display: 'flex', gap: '0.5rem', alignItems: 'center', flexDirection: 'row' }}>
              <input type="checkbox" checked={splitHalf} onChange={(e) => setSplitHalf(e.target.checked)} />
              <span>{dict.finSplitHalf}</span>
            </label>
            <div className={`field ${styles.fullSpan}`}>
              <span className="field-label">{dict.finSellerTaxMode}</span>
              <div style={{ display: 'flex', gap: '0.5rem', flexWrap: 'wrap' }}>
                <button type="button" className={`btn btn-sm ${!useStampDuty ? 'btn-primary' : 'btn-secondary'}`} onClick={() => setUseStampDuty(false)}>
                  {dict.finUseSbt}
                </button>
                <button type="button" className={`btn btn-sm ${useStampDuty ? 'btn-primary' : 'btn-secondary'}`} onClick={() => setUseStampDuty(true)}>
                  {dict.finUseStamp}
                </button>
              </div>
            </div>
          </div>
          <p style={{ fontSize: '0.82rem', color: transferFees.stimulusApplied ? '#059669' : 'var(--text-muted)', margin: '0.5rem 0 0.75rem' }}>
            {transferFees.stimulusApplied ? dict.finStimulusApplied : dict.finStimulusOverCap}
          </p>
          <div className={styles.highlight}>
            <span>{dict.finBuyerTotal}</span>
            <strong data-testid="transfer-buyer-total">
              {formatPrice(transferFees.buyerTotal, currency, locale, exchangeRates.rates)}
            </strong>
          </div>
          <div className={styles.breakdown}>
            <div>
              <span>{dict.finTransferFee}</span>
              <strong>{formatPrice(transferFees.transferFeeTotal, currency, locale, exchangeRates.rates)}</strong>
            </div>
            <div>
              <span>{dict.finMortgageFee}</span>
              <strong>{formatPrice(transferFees.mortgageFee, currency, locale, exchangeRates.rates)}</strong>
            </div>
            <div>
              <span>{useStampDuty ? dict.finUseStamp : dict.finUseSbt}</span>
              <strong>{formatPrice(useStampDuty ? transferFees.stampDuty : transferFees.specificBusinessTax, currency, locale, exchangeRates.rates)}</strong>
            </div>
            <div>
              <span>{dict.finSellerTotal}</span>
              <strong>{formatPrice(transferFees.sellerTaxAndFeeTotal, currency, locale, exchangeRates.rates)}</strong>
            </div>
          </div>
        </div>
      ) : null}

      {activeTab === 'yield' ? (
        <div data-testid="fin-panel-yield">
          <div className={styles.inputs}>
            <label className="field">
              <span className="field-label">{dict.loanPrice}</span>
              <input type="number" min={0} step={100000} className="input" value={price} onChange={(e) => setPrice(Math.max(0, Number(e.target.value) || 0))} />
            </label>
            <label className="field">
              <span className="field-label">{dict.finMonthlyRent}</span>
              <input type="number" min={0} step={1000} className="input" value={monthlyRent} onChange={(e) => setMonthlyRent(Math.max(0, Number(e.target.value) || 0))} />
            </label>
            <label className="field">
              <span className="field-label">{dict.finCommonFeeAnnual}</span>
              <input type="number" min={0} step={1000} className="input" value={annualCommonFee} onChange={(e) => setAnnualCommonFee(Math.max(0, Number(e.target.value) || 0))} />
            </label>
            <label className="field">
              <span className="field-label">{dict.finMaintTaxAnnual}</span>
              <input type="number" min={0} step={1000} className="input" value={annualMaintTax} onChange={(e) => setAnnualMaintTax(Math.max(0, Number(e.target.value) || 0))} />
            </label>
            <label className={`field ${styles.fullSpan}`}>
              <span className="field-label">{dict.finVacancyRate}: <strong>{vacancyRate}%</strong></span>
              <input type="range" className={styles.slider} min={0} max={40} step={1} value={vacancyRate} onChange={(e) => setVacancyRate(Number(e.target.value))} />
            </label>
          </div>
          <div className={styles.highlight}>
            <span>{dict.finNetYield}</span>
            <strong data-testid="yield-net-pct">{rentalYield.netYieldPercent.toFixed(2)}%</strong>
          </div>
          <div className={styles.breakdown}>
            <div>
              <span>{dict.finGrossYield}</span>
              <strong>{rentalYield.grossYieldPercent.toFixed(2)}%</strong>
            </div>
            <div>
              <span>{dict.finMonthlyCashFlow}</span>
              <strong style={{ color: rentalYield.monthlyCashFlow >= 0 ? '#059669' : '#dc2626' }}>
                {formatPrice(rentalYield.monthlyCashFlow, currency, locale, exchangeRates.rates)}
              </strong>
            </div>
            <div>
              <span>{dict.finCashOnCash}</span>
              <strong>{rentalYield.cashOnCashPercent.toFixed(2)}%</strong>
            </div>
            <div>
              <span>{dict.finPaybackYears}</span>
              <strong>{rentalYield.paybackYears !== null ? `${rentalYield.paybackYears} yrs` : '-'}</strong>
            </div>
          </div>
        </div>
      ) : null}

      {bankRates.length > 0 ? <p className={styles.disclaimer}>{dict.bankRateDisclaimer}</p> : null}
    </section>
  );
}
