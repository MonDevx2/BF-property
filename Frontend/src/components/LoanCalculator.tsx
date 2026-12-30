'use client';

import React, { useEffect, useMemo, useState } from 'react';
import { Calculator, ChevronDown, ChevronUp, Landmark } from 'lucide-react';
import type { ApiResponse, BankInterestRate } from '@/lib/types';
import { apiProxy } from '@/lib/api-client';
import { calculateMortgage } from '@/lib/loan';
import { formatPrice } from '@/lib/currency';
import { useApp } from './AppShell';
import styles from './LoanCalculator.module.css';

const TERM_PRESETS = [15, 20, 25, 30];

export function LoanCalculator({
  defaultPrice,
  initialBankRates,
}: {
  defaultPrice: number;
  initialBankRates?: BankInterestRate[];
}) {
  const { dict, currency, locale, exchangeRates } = useApp();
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

      {bankRates.length > 0 ? (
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

      <div className={styles.inputs}>
        <label className="field">
          <span className="field-label">{dict.loanPrice}</span>
          <input
            type="number"
            min={0}
            step={100000}
            className="input"
            value={price}
            onChange={(e) => setPrice(Math.max(0, Number(e.target.value) || 0))}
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

      {bankRates.length > 0 ? <p className={styles.disclaimer}>{dict.bankRateDisclaimer}</p> : null}
    </section>
  );
}
