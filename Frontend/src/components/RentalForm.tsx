'use client';

import React, { useState } from 'react';
import { useRouter } from 'next/navigation';
import type { ApiResponse, Property, Rental } from '@/lib/types';
import { apiProxy, ClientApiError } from '@/lib/api-client';
import { isPromptpayId, todayInThailand, toSatang } from '@/lib/rentals';
import { useApp } from './AppShell';
import hotel from './Hotel.module.css';
import styles from './Rental.module.css';

const RENTED = 3;
const DAYS = Array.from({ length: 28 }, (_, i) => i + 1);

/** A new contract, with the listing it came from if there is one, or the terms of one that exists */
export function RentalForm({ rental, listing }: { rental?: Rental; listing?: Pick<Property, 'id' | 'name' | 'price' | 'status'> }) {
  const { dict } = useApp();
  const router = useRouter();
  const baht = (satang: number | null | undefined) => (satang ? String(satang / 100) : '');
  const [form, setForm] = useState({
    room: rental?.room ?? listing?.name.slice(0, 120) ?? '',
    tenant_name: rental?.tenant_name ?? '',
    tenant_phone: rental?.tenant_phone ?? '',
    rent: String(rental?.rent ?? listing?.price ?? ''),
    deposit: String(rental?.deposit ?? ''),
    starts_on: rental?.starts_on ?? todayInThailand(),
    ends_on: rental?.ends_on ?? '',
    bill_day: String(rental?.bill_day ?? 1),
    days_to_pay: String(rental?.days_to_pay ?? 5),
    promptpay_id: rental?.promptpay_id ?? '',
    water: Boolean(rental?.water_rate),
    water_rate: baht(rental?.water_rate),
    water_start: String(rental?.water_start ?? 0),
    power: Boolean(rental?.power_rate),
    power_rate: baht(rental?.power_rate),
    power_start: String(rental?.power_start ?? 0),
  });
  const [markRented, setMarkRented] = useState(true);
  const [error, setError] = useState('');
  const [busy, setBusy] = useState(false);

  const canMark = listing && listing.status !== RENTED;

  type Name = keyof typeof form;
  const set = (name: Name) => (e: React.ChangeEvent<HTMLInputElement | HTMLSelectElement>) =>
    setForm({ ...form, [name]: e.target.type === 'checkbox' ? (e.target as HTMLInputElement).checked : e.target.value });

  const input = (name: Name, label: string, props: React.InputHTMLAttributes<HTMLInputElement> = {}, wide = false) => (
    <label className={`field ${wide ? styles.wide : ''}`}>
      <span className="field-label">{label}</span>
      <input className="input" value={String(form[name])} onChange={set(name)} {...props} />
    </label>
  );
  const number = { type: 'number', inputMode: 'numeric' as const, step: 1 };

  const meter = (kind: 'water' | 'power', label: string) => (
    <div className={hotel.stack} style={{ gap: '0.75rem' }}>
      <label className={styles.check}>
        <input type="checkbox" checked={form[kind]} onChange={set(kind)} />
        <span>{label}</span>
      </label>
      {form[kind] ? (
        <div className={styles.fields}>
          {input(`${kind}_rate`, dict.rentalRate, { type: 'number', inputMode: 'decimal', step: 0.01, min: 0.01, max: 1000, required: true, 'aria-label': `${label}: ${dict.rentalRate}` })}
          {input(`${kind}_start`, dict.rentalMeterStart, { ...number, min: 0, required: true, 'aria-label': `${label}: ${dict.rentalMeterStart}` })}
        </div>
      ) : null}
    </div>
  );

  const save = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!isPromptpayId(form.promptpay_id)) return setError(dict.rentalErrPromptpay);
    if (form.ends_on && form.ends_on <= form.starts_on) return setError(dict.rentalErrDates);
    setBusy(true);
    setError('');
    const body = {
      property_id: rental ? rental.property_id : (listing?.id ?? null),
      room: form.room,
      tenant_name: form.tenant_name,
      tenant_phone: form.tenant_phone,
      rent: Number(form.rent),
      deposit: Number(form.deposit || 0),
      starts_on: form.starts_on,
      ends_on: form.ends_on || null,
      bill_day: Number(form.bill_day),
      days_to_pay: Number(form.days_to_pay),
      promptpay_id: form.promptpay_id,
      water_rate: form.water ? toSatang(form.water_rate) : null,
      water_start: Number(form.water_start || 0),
      power_rate: form.power ? toSatang(form.power_rate) : null,
      power_start: Number(form.power_start || 0),
    };
    try {
      const res = await apiProxy<ApiResponse<Rental>>(rental ? `rentals/${rental.id}` : 'rentals', {
        method: rental ? 'PUT' : 'POST',
        body: JSON.stringify(body),
      });
      if (canMark && markRented) {
        // The contract is saved either way. The owner can still change the listing by hand
        await apiProxy(`properties/${listing.id}/status`, { method: 'PATCH', body: JSON.stringify({ status: RENTED }) }).catch(
          () => undefined
        );
      }
      router.push(`/rentals/${res.data.id}`);
      router.refresh();
    } catch (err) {
      setError(err instanceof ClientApiError && err.status === 409 ? dict.rentalErrChanged : dict.rentalErrGeneric);
      setBusy(false);
    }
  };

  return (
    <form className={styles.form} onSubmit={save}>
      <section className={`card ${hotel.panel}`}>
        <div className={styles.fields}>
          {input('room', dict.rentalRoom, { required: true, maxLength: 120, placeholder: dict.rentalRoomPlaceholder }, true)}
          {input('tenant_name', dict.rentalTenantName, { required: true, maxLength: 120 })}
          {input('tenant_phone', dict.rentalTenantPhone, { type: 'tel', maxLength: 30 })}
          {input('rent', dict.rentalRent, { ...number, required: true, min: 1, max: 10_000_000 })}
          {input('deposit', dict.rentalDeposit, { ...number, min: 0, max: 50_000_000, placeholder: '0' })}
          {input('starts_on', dict.rentalStarts, { type: 'date', required: true })}
          {input('ends_on', dict.rentalEnds, { type: 'date', min: form.starts_on })}
        </div>
      </section>
      <section className={`card ${hotel.panel}`}>
        <div className={styles.fields}>
          <label className="field">
            <span className="field-label">{dict.rentalBillDay}</span>
            <select className="select" value={form.bill_day} onChange={set('bill_day')}>
              {DAYS.map((d) => (
                <option key={d}>{d}</option>
              ))}
            </select>
          </label>
          {input('days_to_pay', dict.rentalDaysToPay, { ...number, required: true, min: 1, max: 28 })}
          <div className={`field ${styles.wide}`}>
            {input('promptpay_id', dict.rentalPromptpay, { required: true, maxLength: 30, inputMode: 'numeric' })}
            <span className={hotel.small}>{dict.rentalPromptpayHint}</span>
          </div>
        </div>
      </section>
      <section className={`card ${hotel.panel}`}>
        <div>
          <h2 className={hotel.panelTitle}>{dict.rentalByMeter}</h2>
          <span className={hotel.small}>{dict.rentalByMeterHint}</span>
        </div>
        {meter('water', dict.rentalWaterByMeter)}
        {meter('power', dict.rentalPowerByMeter)}
      </section>
      {canMark ? (
        <label className={styles.check}>
          <input type="checkbox" checked={markRented} onChange={(e) => setMarkRented(e.target.checked)} />
          <span>{dict.rentalMarkRented}</span>
        </label>
      ) : null}
      {error ? (
        <div className="alert alert-error" role="alert">
          {error}
        </div>
      ) : null}
      <div className={hotel.actions}>
        <button type="submit" className="btn btn-primary" disabled={busy}>
          {busy ? dict.loading : rental ? dict.saveChanges : dict.rentalAdd}
        </button>
        <button type="button" className="btn btn-secondary" onClick={() => router.back()}>
          {dict.cancel}
        </button>
      </div>
    </form>
  );
}
