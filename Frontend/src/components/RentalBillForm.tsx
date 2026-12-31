'use client';

import React, { useState } from 'react';
import type { ApiResponse, Rental, RentalBill } from '@/lib/types';
import { apiProxy, ClientApiError } from '@/lib/api-client';
import { formatBaht } from '@/lib/hotel';
import { meterAmount, todayInThailand } from '@/lib/rentals';
import { useApp } from './AppShell';
import hotel from './Hotel.module.css';
import styles from './Rental.module.css';

type Extra = { label: string; amount: string };

const asNumber = (text: string): number | null => (text.trim() === '' ? null : Number(text));

/** The numbers of one bill: a new one, a draft that waits for the meters, or a correction */
export function RentalBillForm({
  rental, bill, meters, onSaved, onClose,
}: {
  rental: Rental;
  bill?: RentalBill;
  /** What the last bill ended with, for a new one */
  meters?: { water: number; power: number };
  onSaved: (bill: RentalBill) => void;
  onClose?: () => void;
}) {
  const { dict, locale } = useApp();
  const isDraft = !bill || bill.status === 'draft';
  // A bill that went out keeps its rates, a draft takes the contract's
  const waterRate = isDraft ? rental.water_rate : bill.water_rate;
  const powerRate = isDraft ? rental.power_rate : bill.power_rate;
  const [month, setMonth] = useState(todayInThailand().slice(0, 7));
  const [rent, setRent] = useState(String(bill?.rent ?? rental.rent));
  const [waterFrom, setWaterFrom] = useState(String(bill?.water_from ?? meters?.water ?? rental.water_start));
  const [waterTo, setWaterTo] = useState(String(bill?.water_to ?? ''));
  const [powerFrom, setPowerFrom] = useState(String(bill?.power_from ?? meters?.power ?? rental.power_start));
  const [powerTo, setPowerTo] = useState(String(bill?.power_to ?? ''));
  const [extras, setExtras] = useState<Extra[]>(bill?.extras.map((e) => ({ label: e.label, amount: String(e.amount) })) ?? []);
  const [due, setDue] = useState(bill && !isDraft ? bill.due_on : '');
  const [error, setError] = useState('');
  const [busy, setBusy] = useState(false);

  const water = waterRate ? meterAmount(asNumber(waterFrom), asNumber(waterTo), waterRate) : 0;
  const power = powerRate ? meterAmount(asNumber(powerFrom), asNumber(powerTo), powerRate) : 0;
  const others = extras.reduce((sum, e) => sum + (Number(e.amount) || 0), 0);
  const total = water === null || power === null ? null : Number(rent || 0) + water + power + others;

  const save = async (issue: boolean) => {
    const lower = (from: string, to: string) => to.trim() !== '' && Number(to) < Number(from);
    if ((waterRate && lower(waterFrom, waterTo)) || (powerRate && lower(powerFrom, powerTo))) {
      return setError(dict.rentalErrMeter);
    }
    if (total !== null && total <= 0) return setError(dict.rentalErrTotal);
    setBusy(true);
    setError('');
    const body = {
      month: bill ? undefined : `${month}-01`,
      rent: Number(rent || 0),
      water_from: waterRate ? asNumber(waterFrom) : null,
      water_to: waterRate ? asNumber(waterTo) : null,
      power_from: powerRate ? asNumber(powerFrom) : null,
      power_to: powerRate ? asNumber(powerTo) : null,
      extras: extras.filter((e) => e.label.trim() || e.amount).map((e) => ({ label: e.label.trim(), amount: Number(e.amount) || 0 })),
      due_on: due || null,
      issue,
    };
    try {
      const res = await apiProxy<ApiResponse<RentalBill>>(bill ? `rental-bills/${bill.id}` : `rentals/${rental.id}/bills`, {
        method: bill ? 'PUT' : 'POST',
        body: JSON.stringify(body),
      });
      onSaved(res.data);
    } catch (err) {
      const conflict = err instanceof ClientApiError && err.status === 409;
      setError(conflict ? (bill ? dict.rentalErrLaterBill : dict.rentalErrMonth) : dict.rentalErrGeneric);
    } finally {
      setBusy(false);
    }
  };

  const number = { className: 'input', type: 'number', inputMode: 'numeric' as const, step: 1 };
  const meter = (
    label: string, from: string, setFrom: (v: string) => void, to: string, setTo: (v: string) => void, amount: number | null
  ) => (
    <fieldset className={styles.meter}>
      <legend>
        {label}
        {amount !== null && to ? <span className={hotel.small}> · {formatBaht(amount, locale)}</span> : null}
      </legend>
      <label className="field">
        <span className="field-label">{dict.rentalMeterFrom}</span>
        <input {...number} min={0} max={99_999_999} required aria-label={`${label}: ${dict.rentalMeterFrom}`} value={from} onChange={(e) => setFrom(e.target.value)} />
      </label>
      <label className="field">
        <span className="field-label">{dict.rentalMeterTo}</span>
        <input {...number} min={0} max={99_999_999} aria-label={`${label}: ${dict.rentalMeterTo}`} value={to} onChange={(e) => setTo(e.target.value)} />
      </label>
    </fieldset>
  );

  return (
    <form
      className={hotel.stack}
      style={{ gap: '0.95rem' }}
      onSubmit={(e) => {
        e.preventDefault();
        void save(true);
      }}
    >
      {bill ? null : (
        <label className="field">
          <span className="field-label">{dict.rentalBillMonth}</span>
          <input className="input" type="month" required value={month} onChange={(e) => setMonth(e.target.value)} />
        </label>
      )}
      <label className="field">
        <span className="field-label">{dict.rentalRent}</span>
        <input {...number} required min={0} max={10_000_000} value={rent} onChange={(e) => setRent(e.target.value)} />
      </label>
      {waterRate ? meter(dict.rentalLineWater, waterFrom, setWaterFrom, waterTo, setWaterTo, water) : null}
      {powerRate ? meter(dict.rentalLinePower, powerFrom, setPowerFrom, powerTo, setPowerTo, power) : null}
      <div className={hotel.stack} style={{ gap: '0.55rem' }}>
        <strong style={{ fontSize: '0.94rem' }}>{dict.rentalExtras}</strong>
        {extras.map((extra, i) => {
          const change = (patch: Partial<Extra>) => setExtras(extras.map((e, j) => (j === i ? { ...e, ...patch } : e)));
          return (
            <div key={i} className={styles.extra}>
              <input className="input" required maxLength={80} placeholder={dict.rentalExtraLabel} aria-label={dict.rentalExtraLabel} value={extra.label} onChange={(e) => change({ label: e.target.value })} />
              <input {...number} required placeholder={dict.rentalExtraAmount} aria-label={dict.rentalExtraAmount} title={dict.rentalExtraAmount} value={extra.amount} onChange={(e) => change({ amount: e.target.value })} />
              <button type="button" className="btn btn-ghost btn-sm" aria-label={dict.cancel} onClick={() => setExtras(extras.filter((_, j) => j !== i))}>
                ✕
              </button>
            </div>
          );
        })}
        {extras.length < 10 ? (
          <button type="button" className="btn btn-secondary btn-sm" style={{ alignSelf: 'flex-start' }} onClick={() => setExtras([...extras, { label: '', amount: '' }])}>
            {dict.rentalExtraAdd}
          </button>
        ) : null}
      </div>
      {isDraft ? null : (
        <label className="field">
          <span className="field-label">{dict.rentalDueOn}</span>
          <input className="input" type="date" required value={due} onChange={(e) => setDue(e.target.value)} />
        </label>
      )}
      <div className={styles.total}>
        <span>{dict.rentalTotal}</span>
        <span data-testid="bill-total">{total === null ? '–' : formatBaht(total, locale)}</span>
      </div>
      {error ? (
        <div className="alert alert-error" role="alert">
          {error}
        </div>
      ) : null}
      <div className={hotel.actions}>
        <button type="submit" className="btn btn-primary" disabled={busy || total === null}>
          {busy ? dict.loading : isDraft ? dict.rentalBillSend : dict.rentalBillResend}
        </button>
        {isDraft ? (
          <button type="button" className="btn btn-secondary" disabled={busy} onClick={() => void save(false)}>
            {dict.rentalBillKeep}
          </button>
        ) : null}
        {onClose ? (
          <button type="button" className="btn btn-ghost" onClick={onClose}>
            {dict.cancel}
          </button>
        ) : null}
      </div>
    </form>
  );
}
