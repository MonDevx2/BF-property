'use client';

import React, { useState } from 'react';
import type { ApiResponse, RoleApplication, UserProfile } from '@/lib/types';
import { apiProxy } from '@/lib/api-client';
import { useApp } from './AppShell';

/** On the profile page: the way from member to agent, and from agent to agency owner. */
export function RoleApplicationCard({
  user,
  initialApplication,
}: {
  user: UserProfile;
  initialApplication: RoleApplication | null;
}) {
  const { dict, toast } = useApp();
  const [application, setApplication] = useState(initialApplication);
  const [target, setTarget] = useState<'agent' | 'agency_owner' | null>(null);
  const [licenseNo, setLicenseNo] = useState(user.license_no ?? '');
  const [agencyName, setAgencyName] = useState(user.agency_name ?? '');
  const [note, setNote] = useState('');
  const [sending, setSending] = useState(false);

  if (user.role !== 'user' && user.role !== 'agent') return null;

  if (application?.status === 'pending') {
    return (
      <section className="card" style={{ padding: '1.25rem', maxWidth: 680, marginTop: '1rem' }}>
        <strong>{dict.applyPending}</strong>
        <p style={{ margin: '0.3rem 0 0', color: 'var(--text-muted)' }}>{dict.applySent}</p>
      </section>
    );
  }

  const send = async (e: React.FormEvent) => {
    e.preventDefault();
    setSending(true);
    try {
      const res = await apiProxy<ApiResponse<RoleApplication>>('role-applications', {
        method: 'POST',
        body: JSON.stringify({
          requested_role: target,
          license_no: licenseNo.trim(),
          agency_name: agencyName.trim() || null,
          note: note.trim() || null,
        }),
      });
      setApplication(res.data);
      toast(dict.applySent, 'success');
    } catch (err) {
      toast(err instanceof Error ? err.message : dict.contactError, 'error');
    } finally {
      setSending(false);
    }
  };

  const options: Array<{ role: 'agent' | 'agency_owner'; title: string; hint: string }> = [
    ...(user.role === 'user' ? [{ role: 'agent' as const, title: dict.applyTitle, hint: dict.applyHint }] : []),
    { role: 'agency_owner', title: dict.applyOwnerTitle, hint: dict.applyOwnerHint },
  ];

  return (
    <section className="card" style={{ padding: '1.25rem', maxWidth: 680, marginTop: '1rem' }}>
      {application?.status === 'rejected' ? (
        <div className="alert alert-error" style={{ marginBottom: '0.9rem' }}>
          {dict.applyRejected}: {application.admin_note}
        </div>
      ) : null}
      <div style={{ display: 'flex', flexDirection: 'column', gap: '0.9rem' }}>
        {options.map((o) => (
          <div key={o.role} style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', gap: '0.75rem', flexWrap: 'wrap' }}>
            <div style={{ flex: 1, minWidth: 220 }}>
              <strong>{o.title}</strong>
              <div style={{ fontSize: '0.88rem', color: 'var(--text-muted)' }}>{o.hint}</div>
            </div>
            {user.email_verified_at ? (
              <button
                type="button"
                className={`btn btn-sm ${target === o.role ? 'btn-secondary' : 'btn-primary'}`}
                onClick={() => setTarget(target === o.role ? null : o.role)}
              >
                {target === o.role ? dict.cancel : o.title}
              </button>
            ) : null}
          </div>
        ))}
      </div>
      {!user.email_verified_at ? (
        <p style={{ margin: '0.75rem 0 0', color: 'var(--text-muted)' }}>{dict.applyVerifyFirst}</p>
      ) : null}
      {target ? (
        <form style={{ display: 'flex', flexDirection: 'column', gap: '0.75rem', marginTop: '1rem' }} onSubmit={send}>
          <label className="field">
            <span className="field-label">{dict.licenseLabel} *</span>
            <input className="input" required minLength={3} maxLength={80} value={licenseNo} onChange={(e) => setLicenseNo(e.target.value)} />
          </label>
          <label className="field">
            <span className="field-label">{dict.agencyLabel}{target === 'agency_owner' ? ' *' : ''}</span>
            <input className="input" required={target === 'agency_owner'} maxLength={120} value={agencyName} onChange={(e) => setAgencyName(e.target.value)} />
          </label>
          <label className="field">
            <span className="field-label">{dict.applyNote}</span>
            <textarea className="textarea" rows={2} maxLength={1000} value={note} onChange={(e) => setNote(e.target.value)} />
          </label>
          <button type="submit" className="btn btn-primary btn-sm" style={{ alignSelf: 'flex-end' }} disabled={sending}>
            {sending ? dict.loading : dict.applySend}
          </button>
        </form>
      ) : null}
    </section>
  );
}
