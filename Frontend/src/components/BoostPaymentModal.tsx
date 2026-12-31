'use client';

import React, { useEffect, useState } from 'react';
import type { ApiResponse, BoostOrder, BoostPayment, Property } from '@/lib/types';
import { apiProxy, ClientApiError } from '@/lib/api-client';
import { fill, formatBaht } from '@/lib/hotel';
import { useApp } from './AppShell';
import { QrCode } from './QrCode';

export function BoostPaymentModal({ property, onClose }: { property: Property; onClose: () => void }) {
  const { dict, locale } = useApp();
  const [payment, setPayment] = useState<BoostPayment | null>(null);
  const [slip, setSlip] = useState<File | null>(null);
  const [error, setError] = useState('');
  const [busy, setBusy] = useState(false);

  // Opening the window opens the order, or finds the one that is already there
  useEffect(() => {
    let left = false;
    apiProxy<ApiResponse<BoostPayment>>(`properties/${property.id}/boost-orders`, { method: 'POST' })
      .then((res) => !left && setPayment(res.data))
      .catch(() => !left && setError(dict.contactError));
    return () => {
      left = true;
    };
  }, [property.id, dict.contactError]);

  const send = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!slip || !payment) return;
    setBusy(true);
    setError('');
    const body = new FormData();
    body.set('slip', slip);
    try {
      const res = await apiProxy<ApiResponse<BoostOrder>>(`boost-orders/${payment.order.id}/slip`, { method: 'POST', body });
      setPayment({ ...payment, order: res.data });
    } catch (err) {
      setError(err instanceof ClientApiError && err.status === 409 ? dict.boostSlipUsed : dict.contactError);
    } finally {
      setBusy(false);
    }
  };

  const cancel = async () => {
    if (!payment) return;
    setBusy(true);
    try {
      await apiProxy(`boost-orders/${payment.order.id}`, { method: 'DELETE' });
      onClose();
    } catch {
      setError(dict.contactError);
      setBusy(false);
    }
  };

  const order = payment?.order;
  return (
    <div className="modal-backdrop">
      <div className="modal-card" role="dialog" aria-label={dict.boostBuyTitle} style={{ display: 'flex', flexDirection: 'column', gap: '0.85rem' }}>
        <div>
          <h3 style={{ margin: 0 }}>{dict.boostBuyTitle}</h3>
          <div style={{ color: 'var(--text-muted)' }}>{property.name}</div>
        </div>
        {error ? <div className="alert alert-error" role="alert">{error}</div> : null}
        {!payment && !error ? <p style={{ margin: 0 }}>{dict.loading}</p> : null}
        {order?.status === 'checking' ? <div className="alert alert-info">{dict.boostChecking}</div> : null}
        {payment && order && order.status !== 'checking' ? (
          <>
            {order.status === 'rejected' ? (
              <div className="alert alert-error">
                <strong>{dict.boostSlipRejected}:</strong> {order.note}
              </div>
            ) : null}
            <strong style={{ fontSize: '1.4rem', textAlign: 'center' }}>{formatBaht(order.amount, locale)}</strong>
            <QrCode text={payment.qr_payload} label={fill(dict.hotelPayTo, { id: payment.promptpay_id })} />
            <div style={{ textAlign: 'center', fontSize: '0.88rem', color: 'var(--text-muted)' }}>
              {fill(dict.hotelPayTo, { id: payment.promptpay_id })}
            </div>
            <p style={{ margin: 0, fontSize: '0.9rem' }}>{dict.boostBuyHow}</p>
            <form onSubmit={send} style={{ display: 'flex', flexDirection: 'column', gap: '0.75rem' }}>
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
        ) : null}
        <div style={{ display: 'flex', justifyContent: 'space-between', gap: '0.5rem' }}>
          {order && order.status !== 'checking' ? (
            <button type="button" className="btn btn-ghost btn-sm" disabled={busy} onClick={() => void cancel()}>
              {dict.boostCancelOrder}
            </button>
          ) : (
            <span />
          )}
          <button type="button" className="btn btn-secondary btn-sm" onClick={onClose}>
            {dict.close}
          </button>
        </div>
      </div>
    </div>
  );
}
