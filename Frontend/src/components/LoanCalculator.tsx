'use client';

import React, { useMemo, useState } from 'react';
import { Calculator } from 'lucide-react';
import { calculateMortgage } from '@/lib/loan';
import { formatPrice } from '@/lib/currency';
import { useApp } from './AppShell';
import styles from './LoanCalculator.module.css';

export function LoanCalculator({ defaultPrice }: { defaultPrice: number }) {
  const { dict, currency, locale } = useApp();
  const [price, setPrice] = useState(defaultPrice > 0 ? defaultPrice : 3_000_000);
  const [downPct, setDownPct] = useState(15);
  const [rate, setRate] = useState(5.5);
  const [years, setYears] = useState(30);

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

  return (
    <section className={`card ${styles.wrapper}`} aria-label={dict.loanTitle}>
      <div className={styles.titleRow}>
        <Calculator size={20} />
        <div>
          <h3>{dict.loanTitle}</h3>
          <p>{dict.loanSubtitle}</p>
        </div>
      </div>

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

        <label className="field">
          <span className="field-label">
            {dict.loanDownPayment}: <strong>{downPct}%</strong>
          </span>
          <input
            type="range"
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
            min={0}
            max={15}
            step={0.1}
            value={rate}
            onChange={(e) => setRate(Number(e.target.value))}
          />
        </label>

        <label className="field">
          <span className="field-label">
            {dict.loanYears}: <strong>{years}</strong>
          </span>
          <input
            type="range"
            min={1}
            max={35}
            step={1}
            value={years}
            onChange={(e) => setYears(Number(e.target.value))}
          />
        </label>
      </div>

      <div className={styles.highlight}>
        <span>{dict.loanMonthlyPayment}</span>
        <strong data-testid="monthly-payment">
          {formatPrice(result.monthlyPayment, currency, locale)}
        </strong>
      </div>

      <div className={styles.breakdown}>
        <div>
          <span>{dict.loanDownAmount}</span>
          <strong>{formatPrice(result.downPayment, currency, locale)}</strong>
        </div>
        <div>
          <span>{dict.loanAmount}</span>
          <strong>{formatPrice(result.loanAmount, currency, locale)}</strong>
        </div>
        <div>
          <span>{dict.loanFirstPrincipal}</span>
          <strong>{formatPrice(result.firstMonthPrincipal, currency, locale)}</strong>
        </div>
        <div>
          <span>{dict.loanFirstInterest}</span>
          <strong>{formatPrice(result.firstMonthInterest, currency, locale)}</strong>
        </div>
        <div>
          <span>{dict.loanTotalInterest}</span>
          <strong>{formatPrice(result.totalInterest, currency, locale)}</strong>
        </div>
      </div>
    </section>
  );
}
