'use client';

import React, { useCallback, useEffect, useState } from 'react';
import Link from 'next/link';
import { Check, Eye, Undo2 } from 'lucide-react';
import type { AdminPropertyItem, PaginatedResponse } from '@/lib/types';
import { apiProxy, ClientApiError } from '@/lib/api-client';
import { formatPrice } from '@/lib/currency';
import { roleLabel } from '@/lib/roles';
import { useApp } from './AppShell';

/** Listings that wait for a review, oldest first. */
export function ReviewQueue({ onCountChange }: { onCountChange: (count: number) => void }) {
  const { user, dict, toast, locale, currency, exchangeRates } = useApp();
  const [items, setItems] = useState<AdminPropertyItem[] | null>(null);
  const [rejecting, setRejecting] = useState<string | null>(null);
  const [note, setNote] = useState('');
  const [busy, setBusy] = useState(false);

  const load = useCallback(async () => {
    try {
      const res = await apiProxy<PaginatedResponse<AdminPropertyItem>>('admin/properties?status=pending&limit=50');
      setItems(res.data);
      onCountChange(res.meta.total);
    } catch {
      toast(dict.contactError, 'error');
    }
  }, [dict, onCountChange, toast]);

  useEffect(() => {
    void load();
    // Once, when the tab opens
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  const decide = async (item: AdminPropertyItem, approve: boolean) => {
    setBusy(true);
    try {
      await apiProxy(`admin/properties/${item.id}/review`, {
        method: 'PATCH',
        body: JSON.stringify(approve ? { approve, submitted_at: item.submitted_at } : { approve, note: note.trim() }),
      });
      toast(dict.actionDone, 'success');
      setRejecting(null);
      setNote('');
    } catch (err) {
      const changed = err instanceof ClientApiError && err.status === 409;
      toast(changed ? dict.reviewChanged : dict.contactError, 'error');
    } finally {
      await load();
      setBusy(false);
    }
  };

  if (!items) return <p>{dict.loading}</p>;
  if (items.length === 0) return <div className="empty-state">{dict.reviewEmpty}</div>;

  return (
    <div style={{ display: 'flex', flexDirection: 'column', gap: '0.75rem' }} data-testid="review-queue">
      {items.map((p) => {
        const own = p.owner_email === user?.email && user?.role !== 'admin';
        return (
          <div key={p.id} className="card" style={{ padding: '1rem' }}>
            <div style={{ display: 'flex', justifyContent: 'space-between', gap: '0.75rem', flexWrap: 'wrap' }}>
              <div style={{ minWidth: 0 }}>
                <strong>{p.name}</strong>
                <div style={{ fontSize: '0.88rem', marginTop: 2 }}>
                  {formatPrice(p.price, currency, locale, exchangeRates.rates)} · {p.province} ·{' '}
                  {p.listing_intent === 'rent' ? dict.intentRent : dict.intentSale}
                </div>
                <div style={{ fontSize: '0.82rem', color: 'var(--text-muted)', marginTop: 2 }}>
                  {p.owner_name} ({roleLabel(p.owner_role, dict)}) · {p.owner_email}
                </div>
                <div style={{ display: 'flex', gap: '0.4rem', flexWrap: 'wrap', marginTop: 6 }}>
                  {!p.owner_email_verified ? (
                    <span className="badge" style={{ background: '#d97706', color: '#fff' }}>{dict.ownerEmailNotVerified}</span>
                  ) : null}
                  {p.owner_suspended ? (
                    <span className="badge" style={{ background: '#dc2626', color: '#fff' }}>{dict.accountSuspended}</span>
                  ) : null}
                  {p.open_reports > 0 ? (
                    <span className="badge" style={{ background: '#dc2626', color: '#fff' }}>
                      {dict.adminReports}: {p.open_reports}
                    </span>
                  ) : null}
                </div>
              </div>
              <div style={{ display: 'flex', gap: '0.4rem', flexWrap: 'wrap', alignItems: 'flex-start' }}>
                <Link href={`/properties/${p.slug}`} target="_blank" className="btn btn-secondary btn-sm">
                  <Eye size={14} /> {dict.viewListing}
                </Link>
                {own ? (
                  <span style={{ fontSize: '0.82rem', color: 'var(--text-muted)', maxWidth: 200 }}>{dict.reviewOwnListing}</span>
                ) : (
                  <>
                    <button
                      type="button"
                      className="btn btn-primary btn-sm"
                      disabled={busy || p.owner_suspended}
                      onClick={() => void decide(p, true)}
                    >
                      <Check size={14} /> {dict.reviewApprove}
                    </button>
                    <button
                      type="button"
                      className="btn btn-secondary btn-sm"
                      disabled={busy}
                      onClick={() => {
                        setRejecting(rejecting === p.id ? null : p.id);
                        setNote('');
                      }}
                    >
                      <Undo2 size={14} /> {dict.reviewReject}
                    </button>
                  </>
                )}
              </div>
            </div>
            {rejecting === p.id ? (
              <form
                style={{ display: 'flex', gap: '0.5rem', marginTop: '0.75rem', flexWrap: 'wrap' }}
                onSubmit={(e) => {
                  e.preventDefault();
                  void decide(p, false);
                }}
              >
                <textarea
                  className="textarea"
                  rows={2}
                  required
                  maxLength={1000}
                  autoFocus
                  aria-label={dict.reviewNoteLabel}
                  placeholder={dict.reviewRejectPlaceholder}
                  style={{ flex: 1, minWidth: 220 }}
                  value={note}
                  onChange={(e) => setNote(e.target.value)}
                />
                <button type="submit" className="btn btn-danger btn-sm" disabled={busy || !note.trim()}>
                  {dict.reviewReject}
                </button>
              </form>
            ) : null}
          </div>
        );
      })}
    </div>
  );
}
