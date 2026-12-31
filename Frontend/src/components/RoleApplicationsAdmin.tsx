'use client';

import React, { useEffect, useState } from 'react';
import type { AdminRoleApplication, ApiResponse } from '@/lib/types';
import { apiProxy } from '@/lib/api-client';
import { roleLabel } from '@/lib/roles';
import { useApp } from './AppShell';

export function RoleApplicationsAdmin({ onCountChange }: { onCountChange: (count: number) => void }) {
  const { dict, toast } = useApp();
  const [items, setItems] = useState<AdminRoleApplication[] | null>(null);
  const [rejecting, setRejecting] = useState<string | null>(null);
  const [note, setNote] = useState('');
  const [busy, setBusy] = useState(false);

  const load = async () => {
    try {
      const res = await apiProxy<ApiResponse<AdminRoleApplication[]>>('admin/role-applications');
      setItems(res.data);
      onCountChange(res.data.filter((a) => a.status === 'pending').length);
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
      await apiProxy(`admin/role-applications/${id}`, {
        method: 'PATCH',
        body: JSON.stringify({ approve, admin_note: approve ? null : note.trim() }),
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
  if (items.length === 0) return <div className="empty-state">{dict.applicationsEmpty}</div>;

  return (
    <div style={{ display: 'flex', flexDirection: 'column', gap: '0.75rem' }}>
      <p style={{ margin: 0, color: 'var(--text-muted)' }}>{dict.applicationCheckHint}</p>
      {items.map((a) => (
        <div key={a.id} className="card" style={{ padding: '1rem' }}>
          <div style={{ display: 'flex', justifyContent: 'space-between', gap: '0.75rem', flexWrap: 'wrap' }}>
            <div>
              <strong>{a.display_name}</strong>{' '}
              <span className="badge badge-type">
                {roleLabel(a.current_role, dict)} → {roleLabel(a.requested_role, dict)}
              </span>
              <div style={{ fontSize: '0.85rem', color: 'var(--text-muted)', marginTop: 2 }}>
                {[a.email, a.phone].filter(Boolean).join(' · ')}
              </div>
              <div style={{ fontSize: '0.88rem', marginTop: 4 }}>
                {dict.licenseLabel}: <strong>{a.license_no}</strong>
                {a.agency_name ? <> · {dict.agencyLabel}: <strong>{a.agency_name}</strong></> : null}
              </div>
              {a.note ? <p style={{ margin: '0.35rem 0 0' }}>{a.note}</p> : null}
              {a.admin_note ? <p style={{ margin: '0.35rem 0 0', color: 'var(--text-muted)' }}>{a.admin_note}</p> : null}
            </div>
            {a.status === 'pending' ? (
              <div style={{ display: 'flex', gap: '0.4rem', alignItems: 'flex-start' }}>
                <button type="button" className="btn btn-primary btn-sm" disabled={busy} onClick={() => void decide(a.id, true)}>
                  {dict.applicationApprove}
                </button>
                <button
                  type="button"
                  className="btn btn-secondary btn-sm"
                  disabled={busy}
                  onClick={() => {
                    setRejecting(rejecting === a.id ? null : a.id);
                    setNote('');
                  }}
                >
                  {dict.applicationReject}
                </button>
              </div>
            ) : (
              <span style={{ color: 'var(--text-muted)', fontSize: '0.85rem' }}>
                {a.status === 'approved' ? dict.applicationApproved : dict.applicationReject}
              </span>
            )}
          </div>
          {rejecting === a.id ? (
            <form
              style={{ display: 'flex', gap: '0.5rem', marginTop: '0.75rem', flexWrap: 'wrap' }}
              onSubmit={(e) => {
                e.preventDefault();
                void decide(a.id, false);
              }}
            >
              <input
                className="input"
                required
                maxLength={1000}
                autoFocus
                aria-label={dict.suspendReason}
                placeholder={dict.applicationRejectPlaceholder}
                style={{ flex: 1, minWidth: 220 }}
                value={note}
                onChange={(e) => setNote(e.target.value)}
              />
              <button type="submit" className="btn btn-danger btn-sm" disabled={busy || !note.trim()}>
                {dict.applicationReject}
              </button>
            </form>
          ) : null}
        </div>
      ))}
    </div>
  );
}
