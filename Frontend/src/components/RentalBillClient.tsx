'use client';

import React, { useState } from 'react';
import Link from 'next/link';
import { ArrowLeft, Printer } from 'lucide-react';
import type { ApiResponse, RentalBill, RentalBillDetail } from '@/lib/types';
import { apiProxy, ClientApiError } from '@/lib/api-client';
import { fill, formatBaht, formatDay, formatMoment } from '@/lib/hotel';
import { billStatus, formatMonth, formatRate } from '@/lib/rentals';
import { useApp } from './AppShell';
import { ConfirmButton } from './ConfirmButton';
import { QrCode } from './QrCode';
import { RentalBillForm } from './RentalBillForm';
import hotel from './Hotel.module.css';
import styles from './Rental.module.css';

export function RentalBillClient({ initial }: { initial: RentalBillDetail }) {
  const { dict } = useApp();
  const [detail, setDetail] = useState(initial);
  const [editing, setEditing] = useState(false);
  const { bill, rental } = detail;

  // The QR code and the last meters come with the whole bill, so it is read again after each change
  const reload = async () => {
    const res = await apiProxy<ApiResponse<RentalBillDetail>>(`rental-bills/${bill.id}`);
    setDetail(res.data);
    setEditing(false);
  };

  const isDraft = bill.status === 'draft';
  const open = bill.status === 'waiting' || bill.status === 'rejected';
  return (
    <div className="container" style={{ paddingTop: '1.5rem', paddingBottom: '2.5rem' }}>
      <div className={`no-print ${hotel.actions}`} style={{ justifyContent: 'space-between', marginBottom: '1rem' }}>
        <Link href={`/rentals/${rental.id}`} className="btn btn-secondary btn-sm">
          <ArrowLeft size={15} /> {rental.room}
        </Link>
        {isDraft ? null : (
          <button type="button" className="btn btn-secondary btn-sm" onClick={() => window.print()}>
            <Printer size={15} /> {dict.rentalPrint}
          </button>
        )}
      </div>
      <div className={hotel.columns}>
        <Sheet detail={detail} />
        <div className={`no-print ${hotel.stack}`}>
          {rental.is_owner ? (
            <>
              {bill.status === 'checking' ? <CheckSlip bill={bill} onDone={reload} /> : null}
              {isDraft || editing ? (
                <section className={`card ${hotel.panel}`}>
                  <h2 className={hotel.panelTitle}>{isDraft ? dict.rentalBillMeters : dict.rentalBillEdit}</h2>
                  <RentalBillForm rental={rental} bill={bill} onSaved={() => void reload()} onClose={isDraft ? undefined : () => setEditing(false)} />
                </section>
              ) : null}
              {open && !editing ? <MarkPaid bill={bill} onDone={reload} /> : null}
              {isDraft || open ? <Change bill={bill} onEdit={open && !editing ? () => setEditing(true) : undefined} onDone={reload} /> : null}
            </>
          ) : (
            <Pay detail={detail} onDone={reload} />
          )}
          {bill.has_slip && bill.status !== 'checking' ? (
            <section className={`card ${hotel.panel}`}>
              <h2 className={hotel.panelTitle}>{dict.rentalSlipPhoto}</h2>
              <Slip bill={bill} />
            </section>
          ) : null}
        </div>
      </div>
    </div>
  );
}

/** The bill itself. It is what gets printed, and once paid it is the receipt. */
function Sheet({ detail: { bill, rental } }: { detail: RentalBillDetail }) {
  const { dict, locale } = useApp();
  const status = billStatus(bill, dict);
  const paid = bill.status === 'paid';
  const how = { slip: dict.rentalPaidSlip, cash: dict.rentalPaidCash, transfer: dict.rentalPaidTransfer };
  const line = (label: string, amount: number, small?: string) => (
    <div key={label}>
      <dt>
        {label}
        {small ? <div className={hotel.small}>{small}</div> : null}
      </dt>
      <dd>{formatBaht(amount, locale)}</dd>
    </div>
  );
  const units = (from: number | null, to: number | null, rate: number | null) =>
    from !== null && to !== null && rate !== null
      ? fill(dict.rentalLineUnits, { from, to, n: to - from, rate: formatRate(rate, locale) })
      : undefined;
  return (
    <article className={`card ${styles.sheet}`}>
      <div className={styles.sheetHead}>
        <div>
          <h1>{paid ? dict.rentalReceiptTitle : dict.rentalBillTitle}</h1>
          <div>{formatMonth(bill.month, locale)}</div>
        </div>
        <span className={`badge ${status.badge}`} data-testid="bill-status">
          {status.label}
        </span>
      </div>
      <dl className={hotel.lines}>
        <div>
          <dt>{dict.rentalRoom}</dt>
          <dd>{rental.room}</dd>
        </div>
        <div>
          <dt>{dict.rentalOwner}</dt>
          <dd>{rental.owner_name}</dd>
        </div>
        <div>
          <dt>{dict.rentalTenant}</dt>
          <dd>{rental.tenant_name}</dd>
        </div>
      </dl>
      <dl className={hotel.lines} style={{ borderTop: '1px solid var(--border)', paddingTop: '1rem' }}>
        {bill.rent > 0 ? line(dict.rentalLineRent, bill.rent) : null}
        {bill.water_rate ? line(dict.rentalLineWater, bill.water_amount, units(bill.water_from, bill.water_to, bill.water_rate)) : null}
        {bill.power_rate ? line(dict.rentalLinePower, bill.power_amount, units(bill.power_from, bill.power_to, bill.power_rate)) : null}
        {bill.extras.map((e) => line(e.label, e.amount))}
      </dl>
      {bill.status === 'draft' ? null : (
        <div className={styles.total}>
          <span>{dict.rentalTotal}</span>
          <span>{formatBaht(bill.total, locale)}</span>
        </div>
      )}
      <div className={hotel.small}>
        {paid && bill.paid_at
          ? `${fill(dict.rentalPaidOn, { time: formatMoment(bill.paid_at, locale) })}${bill.paid_how ? ` · ${how[bill.paid_how]}` : ''}`
          : bill.status === 'draft' || bill.status === 'cancelled'
            ? null
            : fill(dict.rentalDue, { day: formatDay(bill.due_on, locale) })}
      </div>
    </article>
  );
}

function Slip({ bill }: { bill: RentalBill }) {
  const { dict } = useApp();
  const src = `/api/proxy/rental-bills/${bill.id}/slip?at=${encodeURIComponent(bill.slip_at ?? '')}`;
  return (
    <a href={src} target="_blank" rel="noreferrer" style={{ alignSelf: 'center' }}>
      {/* eslint-disable-next-line @next/next/no-img-element */}
      <img className={styles.slip} src={src} alt={dict.rentalSlipPhoto} />
    </a>
  );
}

type Done = () => Promise<void>;

/** Runs one change, then reads the bill again. A refusal means that the bill moved on in the meantime. */
function useChange(onDone: Done) {
  const { dict } = useApp();
  const [error, setError] = useState('');
  const [busy, setBusy] = useState(false);
  const run = async (path: string, init: RequestInit) => {
    setBusy(true);
    setError('');
    try {
      await apiProxy(path, init);
      await onDone();
    } catch (err) {
      const moved = err instanceof ClientApiError && err.status === 409;
      setError(moved ? dict.rentalErrChanged : dict.rentalErrGeneric);
    } finally {
      setBusy(false);
    }
  };
  const box = error ? (
    <div className="alert alert-error" role="alert">
      {error}
    </div>
  ) : null;
  return { run, busy, box, setError };
}

function Pay({ detail, onDone }: { detail: RentalBillDetail; onDone: Done }) {
  const { dict, locale, toast } = useApp();
  const { bill, rental, qr_payload: qr } = detail;
  const [slip, setSlip] = useState<File | null>(null);
  const [error, setError] = useState('');
  const [busy, setBusy] = useState(false);

  if (bill.status === 'checking') return <div className="alert alert-info">{dict.rentalPaySent}</div>;
  if (bill.status !== 'waiting' && bill.status !== 'rejected') return null;

  const send = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!slip) return;
    setBusy(true);
    setError('');
    const body = new FormData();
    body.set('slip', slip);
    try {
      await apiProxy(`rental-bills/${bill.id}/slip`, { method: 'POST', body });
      toast(dict.rentalPaySent, 'success');
      await onDone();
    } catch (err) {
      setError(err instanceof ClientApiError && err.status === 409 ? dict.boostSlipUsed : dict.rentalFileBad);
      setBusy(false);
    }
  };

  return (
    <section className={`card ${hotel.panel}`}>
      <h2 className={hotel.panelTitle}>{dict.rentalPayTitle}</h2>
      {bill.status === 'rejected' && bill.note ? (
        <div className="alert alert-error">
          <strong>{dict.rentalBillRejected}:</strong> {bill.note}
        </div>
      ) : null}
      {qr ? (
        <>
          <div className={`${hotel.price} ${hotel.center}`}>{formatBaht(bill.total, locale)}</div>
          <QrCode text={qr} label={fill(dict.hotelPayTo, { id: rental.promptpay_id })} />
          <div className={hotel.center}>
            <div className={hotel.small}>{fill(dict.hotelPayTo, { id: rental.promptpay_id })}</div>
            <div className={hotel.small}>{dict.rentalPayHow}</div>
          </div>
          <form className={hotel.stack} style={{ gap: '0.85rem' }} onSubmit={send}>
            <label className="field">
              <span className="field-label">{dict.hotelSlipImage}</span>
              <input className="input" type="file" required accept="image/jpeg,image/png,image/webp" onChange={(e) => setSlip(e.target.files?.[0] ?? null)} />
            </label>
            {error ? (
              <div className="alert alert-error" role="alert">
                {error}
              </div>
            ) : null}
            <button type="submit" className="btn btn-accent btn-block" disabled={busy}>
              {busy ? dict.loading : dict.slipSend}
            </button>
          </form>
        </>
      ) : (
        <div className="alert alert-info">{dict.rentalPayNoQr}</div>
      )}
    </section>
  );
}

function CheckSlip({ bill, onDone }: { bill: RentalBill; onDone: Done }) {
  const { dict, locale } = useApp();
  const { run, busy, box } = useChange(onDone);
  const [why, setWhy] = useState<string | null>(null);
  const decide = (body: { approve: boolean; note?: string }) =>
    run(`rental-bills/${bill.id}/decide`, { method: 'POST', body: JSON.stringify(body) });
  return (
    <section className={`card ${hotel.panel}`}>
      <h2 className={hotel.panelTitle}>
        {dict.rentalSlipCheck} {formatBaht(bill.total, locale)}
      </h2>
      <div className="alert alert-info">{dict.rentalSlipCompare}</div>
      <Slip bill={bill} />
      {box}
      {why === null ? (
        <div className={hotel.actions}>
          <button type="button" className="btn btn-primary" disabled={busy} onClick={() => void decide({ approve: true })}>
            {dict.rentalSlipYes}
          </button>
          <button type="button" className="btn btn-secondary" disabled={busy} onClick={() => setWhy('')}>
            {dict.rentalSlipNo}
          </button>
        </div>
      ) : (
        <form
          className={hotel.stack}
          style={{ gap: '0.75rem' }}
          onSubmit={(e) => {
            e.preventDefault();
            void decide({ approve: false, note: why });
          }}
        >
          <label className="field">
            <span className="field-label">{dict.rentalSlipWhy}</span>
            <input className="input" required maxLength={500} value={why} onChange={(e) => setWhy(e.target.value)} />
          </label>
          <div className={hotel.actions}>
            <button type="submit" className="btn btn-danger btn-sm" disabled={busy}>
              {dict.rentalSlipNo}
            </button>
            <button type="button" className="btn btn-secondary btn-sm" onClick={() => setWhy(null)}>
              {dict.cancel}
            </button>
          </div>
        </form>
      )}
    </section>
  );
}

function MarkPaid({ bill, onDone }: { bill: RentalBill; onDone: Done }) {
  const { dict } = useApp();
  const { run, busy, box } = useChange(onDone);
  const mark = (how: 'cash' | 'transfer') =>
    void run(`rental-bills/${bill.id}/paid`, { method: 'POST', body: JSON.stringify({ how }) });
  return (
    <section className={`card ${hotel.panel}`}>
      <h2 className={hotel.panelTitle}>{dict.rentalMarkTitle}</h2>
      {box}
      <div className={hotel.actions}>
        <ConfirmButton label={dict.rentalMarkCash} question={dict.rentalMarkAsk} disabled={busy} onConfirm={() => mark('cash')} />
        <ConfirmButton label={dict.rentalMarkTransfer} question={dict.rentalMarkAsk} disabled={busy} onConfirm={() => mark('transfer')} />
      </div>
    </section>
  );
}

function Change({ bill, onEdit, onDone }: { bill: RentalBill; onEdit?: () => void; onDone: Done }) {
  const { dict } = useApp();
  const { run, busy, box } = useChange(onDone);
  return (
    <div className={hotel.stack} style={{ gap: '0.6rem' }}>
      {box}
      <div className={hotel.actions}>
        {onEdit ? (
          <button type="button" className="btn btn-secondary btn-sm" onClick={onEdit}>
            {dict.rentalBillEdit}
          </button>
        ) : null}
        <ConfirmButton
          label={dict.rentalBillCancel}
          question={dict.rentalBillCancelAsk}
          className="btn btn-ghost btn-sm"
          danger
          disabled={busy}
          onConfirm={() => void run(`rental-bills/${bill.id}`, { method: 'DELETE' })}
        />
      </div>
    </div>
  );
}
