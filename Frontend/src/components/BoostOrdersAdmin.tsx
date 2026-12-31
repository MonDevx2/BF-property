'use client';

import React, { useEffect, useState } from 'react';
import Link from 'next/link';
import type { AdminBoostOrder, ApiResponse } from '@/lib/types';
import { apiProxy } from '@/lib/api-client';
import { formatBaht, formatMoment } from '@/lib/hotel';
import { useApp } from './AppShell';

export function BoostOrdersAdmin({ onCountChange }: { onCountChange: (count: number) => void }) {
  const { dict, locale, toast } = useApp();
  const [items, setItems] = useState<AdminBoostOrder[] | null>(null);
  const [rejecting, setRejecting] = useState<string | null>(null);
  const [note, setNote] = useState('');
  const [busy, setBusy] = useState(false);

  const load = async () => {
    try {
      const res = await apiProxy<ApiResponse<AdminBoostOrder[]>>('admin/boost-orders');
      setItems(res.data);
      onCountChange(res.data.filter((o) => o.status === 'checking').length);
    } catch {
      toast(dict.contactError, 'error');
    }
  };

  useEffect(() => {
    void load();
    // Once, when the tab opens
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  const decide = async (id: string, approve: boolean) => {
    setBusy(true);
    try {
      await apiProxy(`admin/boost-orders/${id}`, {
        method: 'PATCH',
        body: JSON.stringify({ approve, note: approve ? null : note.trim() }),
      });
      setRejecting(null);
      setNote('');
      toast(dict.actionDone, 'success');
    } catch (err) {
      toast(err instanceof Error ? err.message : dict.contactError, 'error');
    } finally {
      await load();
      setBusy(false);
    }
  };

  if (!items) return <p>{dict.loading}</p>;
  if (items.length === 0) return <div className="empty-state">{dict.adminBoostsEmpty}</div>;

  return (
    <div style={{ display: 'flex', flexDirection: 'column', gap: '0.75rem' }}>
      <p style={{ margin: 0, color: 'var(--text-muted)' }}>{dict.adminBoostsHint}</p>
      {items.map((o) => (
        <div key={o.id} className="card" style={{ padding: '1rem', display: 'flex', gap: '1rem', flexWrap: 'wrap' }}>
          {o.slip ? (
            // eslint-disable-next-line @next/next/no-img-element
            <img src={o.slip} alt={dict.hotelSlipImage} style={{ width: 180, maxHeight: 320, objectFit: 'contain', background: 'var(--surface-alt)' }} />
          ) : null}
          <div style={{ flex: 1, minWidth: 220, display: 'flex', flexDirection: 'column', gap: '0.35rem' }}>
            <strong style={{ fontSize: '1.2rem' }}>{formatBaht(o.amount, locale)}</strong>
            {o.listing_slug ? <Link href={`/properties/${o.listing_slug}`}>{o.listing_name}</Link> : <span>{o.listing_name}</span>}
            <span style={{ fontSize: '0.85rem', color: 'var(--text-muted)' }}>
              {[o.owner_name, o.owner_email, o.slip_at ? formatMoment(o.slip_at, locale) : null].filter(Boolean).join(' · ')}
            </span>
            {o.status === 'checking' ? (
              <div style={{ display: 'flex', gap: '0.4rem', marginTop: '0.4rem', flexWrap: 'wrap' }}>
                <button type="button" className="btn btn-primary btn-sm" disabled={busy} onClick={() => void decide(o.id, true)}>
                  {dict.adminBoostApprove}
                </button>
                <button
                  type="button"
                  className="btn btn-secondary btn-sm"
                  disabled={busy}
                  onClick={() => {
                    setRejecting(rejecting === o.id ? null : o.id);
                    setNote('');
                  }}
                >
                  {dict.adminBoostReject}
                </button>
              </div>
            ) : (
              <span style={{ fontSize: '0.88rem' }}>
                {o.status === 'paid' ? dict.adminBoostPaid : `${dict.adminBoostReject}: ${o.note ?? ''}`}
              </span>
            )}
            {rejecting === o.id ? (
              <form
                style={{ display: 'flex', gap: '0.5rem', flexWrap: 'wrap' }}
                onSubmit={(e) => {
                  e.preventDefault();
                  void decide(o.id, false);
                }}
              >
                <input
                  className="input"
                  required
                  maxLength={500}
                  autoFocus
                  aria-label={dict.adminBoostRejectPlaceholder}
                  placeholder={dict.adminBoostRejectPlaceholder}
                  style={{ flex: 1, minWidth: 220 }}
                  value={note}
                  onChange={(e) => setNote(e.target.value)}
                />
                <button type="submit" className="btn btn-danger btn-sm" disabled={busy || !note.trim()}>
                  {dict.adminBoostReject}
                </button>
              </form>
            ) : null}
          </div>
        </div>
      ))}
    </div>
  );
}
