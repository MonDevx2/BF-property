'use client';

import React, { useCallback, useEffect, useState } from 'react';
import Link from 'next/link';
import type { ApiResponse, HotelBooking, HotelCancellationQuote, HotelPromptPayQr, HotelReservation } from '@/lib/types';
import { apiProxy, ClientApiError } from '@/lib/api-client';
import {
  amountDue, bookedRoomName, fill, formatBaht, formatDay, formatMoment, hasPendingSlip, hotelStatus, todayAtHotel,
} from '@/lib/hotel';
import { buildQrSvgPath, encodeQrMatrix } from '@/lib/qr-svg';
import { useApp } from './AppShell';
import styles from './Hotel.module.css';

const REFRESH_MS = 30_000;

type OnChange = (booking: HotelBooking) => void;

export function HotelBookingClient({ initial }: { initial: HotelBooking }) {
  const { dict, locale } = useApp();
  const [booking, setBooking] = useState(initial);
  const r = booking.reservation;
  const status = hotelStatus(booking, dict);

  // The guest is waiting for the hotel: look again now and then while the page is in view
  const waiting = booking.status === 'SENDING' || (r !== null && hasPendingSlip(r));
  useEffect(() => {
    if (!waiting) return;
    const timer = setInterval(() => {
      if (document.hidden) return;
      apiProxy<ApiResponse<HotelBooking>>(`hotel-bookings/${booking.id}`)
        .then((res) => setBooking(res.data))
        .catch(() => undefined);
    }, REFRESH_MS);
    return () => clearInterval(timer);
  }, [waiting, booking.id]);

  return (
    <div className="container" style={{ paddingBottom: '2.5rem' }}>
      <div className="page-header">
        <h1 className="page-title">{r ? bookedRoomName(r, locale) : dict.navHotels}</h1>
        <div className={styles.facts}>
          <span className={`badge ${status.badge}`} data-testid="hotel-status">
            {status.label}
          </span>
          <span>
            {formatDay(booking.check_in_date, locale)} – {formatDay(booking.check_out_date, locale)}
          </span>
          {r ? (
            <span>
              {dict.hotelBookingCode} <strong>{r.confirmation_code}</strong>
            </span>
          ) : null}
        </div>
      </div>

      {r ? (
        <div className={styles.columns}>
          <div className={styles.stack}>
            <Money r={r} />
            {r.cancellable ? <Cancel booking={booking} r={r} onChange={setBooking} /> : null}
          </div>
          <Pay booking={booking} r={r} onChange={setBooking} />
        </div>
      ) : (
        <div className="empty-state">
          <p>{booking.status === 'FAILED' ? dict.hotelFailedNote : dict.hotelSendingNote}</p>
          {booking.status === 'FAILED' ? (
            <Link href="/hotels" className="btn btn-primary">
              {dict.hotelSearchAgain}
            </Link>
          ) : null}
        </div>
      )}
    </div>
  );
}

function Money({ r }: { r: HotelReservation }) {
  const { dict, locale } = useApp();
  const closed = r.status === 'CANCELLED' || r.status === 'NO_SHOW';
  const line = (label: string, amount: number, strong = false) => (
    <div className={strong ? styles.strong : undefined}>
      <dt>{label}</dt>
      <dd>{formatBaht(amount, locale)}</dd>
    </div>
  );
  return (
    <section className={`card ${styles.panel}`}>
      <h2 className={styles.panelTitle}>{dict.hotelMoneyTitle}</h2>
      <dl className={styles.lines}>
        {line(`${dict.hotelMoneyTotal} (${fill(dict.hotelNights, { n: r.nights })})`, r.total_amount)}
        {line(dict.hotelMoneyPaid, r.paid_amount + r.refunded_amount)}
        {r.refunded_amount > 0 ? line(dict.hotelMoneyRefunded, r.refunded_amount) : null}
        {closed ? null : line(dict.hotelMoneyDue, r.balance_due, true)}
      </dl>

      {closed && r.close_reason ? (
        <p className={styles.small}>{fill(dict.hotelCloseReason, { reason: r.close_reason })}</p>
      ) : null}
      {r.refunds.map((f, i) =>
        f.status === 'COMPLETED' ? null : (
          <div key={i} className={`alert ${f.status === 'PENDING' ? 'alert-info' : 'alert-error'}`}>
            {fill(f.status === 'PENDING' ? dict.hotelRefundPending : dict.hotelRefundRejected, {
              amount: formatBaht(f.amount, locale),
            })}
          </div>
        )
      )}

      {r.payments.length > 0 ? (
        <>
          <h3 className={styles.panelTitle}>{dict.hotelSlipsTitle}</h3>
          <dl className={styles.lines}>
            {r.payments.map((p, i) => (
              <div key={i}>
                <dt>
                  {formatBaht(p.amount, locale)}
                  {p.sent_at ? <span className={styles.small}> · {formatMoment(p.sent_at, locale)}</span> : null}
                </dt>
                <dd>
                  {p.status === 'PENDING' ? (
                    <span className="badge badge-negotiating">{dict.hotelSlipPending}</span>
                  ) : p.status === 'FAILED' ? (
                    <span className="badge badge-sold">{dict.hotelSlipFailed}</span>
                  ) : (
                    <span className="badge badge-ready">{dict.hotelSlipCompleted}</span>
                  )}
                </dd>
              </div>
            ))}
          </dl>
        </>
      ) : null}
    </section>
  );
}

function Pay({ booking, r, onChange }: { booking: HotelBooking; r: HotelReservation; onChange: OnChange }) {
  const { dict, locale, toast } = useApp();
  const due = amountDue(r);
  const isDeposit = r.deposit_due > 0;
  const open = ['PENDING', 'CONFIRMED', 'CHECKED_IN'].includes(r.status) && due > 0;
  const pending = hasPendingSlip(r);
  const [qr, setQr] = useState<HotelPromptPayQr | null>(null);
  const [amount, setAmount] = useState(String(due));
  const [slip, setSlip] = useState<File | null>(null);
  const [error, setError] = useState('');
  const [busy, setBusy] = useState(false);

  const loadQr = useCallback(async () => {
    try {
      const res = await apiProxy<ApiResponse<HotelPromptPayQr>>(`hotel-bookings/${booking.id}/promptpay-qr`);
      setQr(res.data);
      setAmount(String(res.data.amount));
      setError('');
    } catch {
      setError(dict.hotelDown);
    }
  }, [booking.id, dict.hotelDown]);

  // The room is only kept once the deposit arrives, so that QR code needs no extra click
  const showNow = open && isDeposit && !pending;
  useEffect(() => {
    if (showNow) void loadQr();
  }, [showNow, loadQr]);

  if (!open) return null;

  const send = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!slip) return;
    setBusy(true);
    setError('');
    const body = new FormData();
    body.set('amount', amount);
    body.set('slip', slip);
    try {
      const res = await apiProxy<ApiResponse<HotelBooking>>(`hotel-bookings/${booking.id}/slips`, { method: 'POST', body });
      toast(dict.hotelSlipSent, 'success');
      setSlip(null);
      setQr(null);
      onChange(res.data);
    } catch (err) {
      setError(err instanceof ClientApiError && err.status < 500 ? dict.hotelErrSlip : dict.hotelDown);
    } finally {
      setBusy(false);
    }
  };

  return (
    <section className={`card ${styles.panel}`}>
      <h2 className={styles.panelTitle}>{isDeposit ? dict.hotelPayDepositTitle : dict.hotelPayBalanceTitle}</h2>
      {pending ? (
        <div className="alert alert-info">{dict.hotelSlipWaiting}</div>
      ) : (
        <>
          <div>
            <div className={styles.price}>{formatBaht(due, locale)}</div>
            {isDeposit && r.deposit_due_at ? (
              <div className={styles.few}>{fill(dict.hotelPayBefore, { time: formatMoment(r.deposit_due_at, locale) })}</div>
            ) : null}
          </div>
          {error ? (
            <div className="alert alert-error" role="alert">
              {error}
            </div>
          ) : null}
          {qr ? (
            <>
              <QrCode text={qr.payload} label={fill(dict.hotelPayTo, { id: qr.prompt_pay_id })} />
              <div className={styles.center}>
                <strong>{qr.merchant_name}</strong>
                <div className={styles.small}>{fill(dict.hotelPayTo, { id: qr.prompt_pay_id })}</div>
                <div className={styles.small}>{dict.hotelPayScan}</div>
              </div>
              <form className={styles.stack} style={{ gap: '0.85rem' }} onSubmit={send}>
                <label className="field">
                  <span className="field-label">{dict.hotelSlipAmount}</span>
                  <input
                    className="input"
                    type="number"
                    required
                    min="1"
                    max={r.balance_due}
                    step="0.01"
                    value={amount}
                    onChange={(e) => setAmount(e.target.value)}
                  />
                </label>
                <label className="field">
                  <span className="field-label">{dict.hotelSlipImage}</span>
                  <input
                    className="input"
                    type="file"
                    required
                    accept="image/jpeg,image/png,image/webp"
                    onChange={(e) => setSlip(e.target.files?.[0] ?? null)}
                  />
                </label>
                <button type="submit" className="btn btn-accent btn-block" disabled={busy}>
                  {busy ? dict.loading : dict.hotelSlipSend}
                </button>
              </form>
            </>
          ) : (
            <button type="button" className="btn btn-primary btn-block" onClick={() => void loadQr()}>
              {error ? dict.hotelRetry : dict.hotelShowQr}
            </button>
          )}
        </>
      )}
    </section>
  );
}

function QrCode({ text, label }: { text: string; label: string }) {
  const { path, viewSize } = buildQrSvgPath(encodeQrMatrix(text), 4);
  return (
    <div className={styles.qr}>
      <svg viewBox={`0 0 ${viewSize} ${viewSize}`} role="img" aria-label={label} shapeRendering="crispEdges">
        <path d={path} fill="#000000" />
      </svg>
    </div>
  );
}

function Cancel({ booking, r, onChange }: { booking: HotelBooking; r: HotelReservation; onChange: OnChange }) {
  const { dict, locale, toast } = useApp();
  const [quote, setQuote] = useState<HotelCancellationQuote | null>(null);
  const [payout, setPayout] = useState('');
  const [reason, setReason] = useState('');
  const [error, setError] = useState('');
  const [busy, setBusy] = useState(false);

  const ask = async () => {
    setBusy(true);
    setError('');
    try {
      const res = await apiProxy<ApiResponse<HotelCancellationQuote>>(`hotel-bookings/${booking.id}/cancellation-quote`);
      if (res.data.cancellable) setQuote(res.data);
      else setError(dict.hotelNotCancellable);
    } catch {
      setError(dict.hotelDown);
    } finally {
      setBusy(false);
    }
  };

  const confirm = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!quote) return;
    setBusy(true);
    setError('');
    try {
      const res = await apiProxy<ApiResponse<HotelBooking>>(`hotel-bookings/${booking.id}/cancel`, {
        method: 'POST',
        body: JSON.stringify({ reason, payout_details: payout, expected_refund: quote.refund }),
      });
      toast(dict.hotelCancelled, 'success');
      onChange(res.data);
    } catch (err) {
      if (err instanceof ClientApiError && err.status === 409) {
        await ask();
        setError(dict.hotelErrRefundChanged);
      } else {
        setError(err instanceof ClientApiError && err.status < 500 ? dict.hotelErrGeneric : dict.hotelDown);
      }
      setBusy(false);
    }
  };

  const errorBox = error ? (
    <div className="alert alert-error" role="alert">
      {error}
    </div>
  ) : null;

  if (!quote) {
    return (
      <section className={`card ${styles.panel}`}>
        {/* Once the free days have passed, the fee is shown when asking to cancel */}
        {r.free_cancel_until && r.late_cancel_fee_percent > 0 && r.free_cancel_until >= todayAtHotel() ? (
          <span className={styles.small}>
            {fill(dict.hotelFreeCancelUntil, { day: formatDay(r.free_cancel_until, locale) })}
          </span>
        ) : null}
        {errorBox}
        <div className={styles.actions}>
          <button type="button" className="btn btn-secondary btn-sm" disabled={busy} onClick={() => void ask()}>
            {dict.hotelCancelBooking}
          </button>
        </div>
      </section>
    );
  }

  return (
    <form className={`card ${styles.panel}`} onSubmit={confirm}>
      <h2 className={styles.panelTitle}>{dict.hotelCancelTitle}</h2>
      <div>
        {quote.fee > 0 ? fill(dict.hotelCancelFee, { fee: formatBaht(quote.fee, locale) }) : dict.hotelCancelFree}{' '}
        {quote.refund > 0 ? (
          <strong>{fill(dict.hotelCancelRefund, { refund: formatBaht(quote.refund, locale) })}</strong>
        ) : null}
      </div>
      {quote.pending_slips > 0 ? <div className="alert alert-info">{dict.hotelCancelPendingSlip}</div> : null}
      {quote.refund > 0 ? (
        <label className="field">
          <span className="field-label">{dict.hotelCancelPayout}</span>
          <input className="input" required maxLength={200} value={payout} onChange={(e) => setPayout(e.target.value)} />
        </label>
      ) : null}
      <label className="field">
        <span className="field-label">{dict.hotelCancelReason}</span>
        <input className="input" maxLength={250} value={reason} onChange={(e) => setReason(e.target.value)} />
      </label>
      {errorBox}
      <div className={styles.actions}>
        <button type="submit" className="btn btn-danger btn-sm" disabled={busy}>
          {busy ? dict.loading : dict.hotelCancelConfirm}
        </button>
        <button type="button" className="btn btn-secondary btn-sm" onClick={() => setQuote(null)}>
          {dict.hotelCancelKeep}
        </button>
      </div>
    </form>
  );
}
