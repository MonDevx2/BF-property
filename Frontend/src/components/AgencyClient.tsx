'use client';

import React, { useState } from 'react';
import { useRouter } from 'next/navigation';
import { LogOut, Pencil, UserMinus, UserPlus } from 'lucide-react';
import type { Agency, AgencyInvitation, AgencyMember, TeamLead } from '@/lib/types';
import { apiProxy, ClientApiError } from '@/lib/api-client';
import { formatPrice } from '@/lib/currency';
import { useApp } from './AppShell';

const cell: React.CSSProperties = { padding: '0.6rem' };
const headRow: React.CSSProperties = { textAlign: 'left', borderBottom: '1px solid var(--border)' };

export function AgencyClient({
  agency,
  invitations,
  leads,
}: {
  agency: Agency | null;
  invitations: AgencyInvitation[];
  leads: TeamLead[];
}) {
  const { user, dict, toast, locale, currency, exchangeRates } = useApp();
  const router = useRouter();
  const [email, setEmail] = useState('');
  const [name, setName] = useState<string | null>(null);
  const [removing, setRemoving] = useState<AgencyMember | null>(null);
  const [leaving, setLeaving] = useState(false);
  const [busy, setBusy] = useState(false);

  /** Runs one change, then reloads the page data from the server. */
  const run = async (path: string, options: RequestInit, done: string, notFound = dict.contactError) => {
    setBusy(true);
    try {
      await apiProxy(path, options);
      toast(done, 'success');
      router.refresh();
      return true;
    } catch (err) {
      const status = err instanceof ClientApiError ? err.status : 0;
      toast(status === 404 ? notFound : err instanceof Error ? err.message : dict.contactError, 'error');
      return false;
    } finally {
      setBusy(false);
    }
  };

  const stageLabel: Record<string, string> = {
    new: dict.crmStageNew,
    contacted: dict.crmStageContacted,
    viewing: dict.crmStageViewing,
    negotiating: dict.crmStageNegotiating,
    closed: dict.crmStageClosed,
    lost: dict.crmStageLost,
  };

  const invitationList = invitations.map((inv) => (
    <div key={inv.agency_id} className="card" style={{ padding: '1.1rem' }}>
      <strong>{inv.agency_name}</strong>
      <div style={{ color: 'var(--text-muted)', fontSize: '0.88rem' }}>{inv.owner_name}</div>
      <p style={{ margin: '0.5rem 0' }}>{dict.agencyAcceptHint}</p>
      <div style={{ display: 'flex', gap: '0.5rem' }}>
        {[true, false].map((accept) => (
          <button
            key={String(accept)}
            type="button"
            className={`btn btn-sm ${accept ? 'btn-primary' : 'btn-secondary'}`}
            disabled={busy}
            onClick={() =>
              void run(
                `agency/invitations/${inv.agency_id}`,
                { method: 'POST', body: JSON.stringify({ accept }) },
                dict.actionDone
              )
            }
          >
            {accept ? dict.agencyAccept : dict.agencyDecline}
          </button>
        ))}
      </div>
    </div>
  ));

  if (!agency?.is_owner) {
    return (
      <div style={{ display: 'flex', flexDirection: 'column', gap: '1rem', maxWidth: 680 }}>
        {agency ? (
          <div className="card" style={{ padding: '1.25rem', display: 'flex', justifyContent: 'space-between', alignItems: 'center', gap: '0.75rem', flexWrap: 'wrap' }}>
            <div>
              <div style={{ color: 'var(--text-muted)', fontSize: '0.88rem' }}>{dict.agencyMemberOf}</div>
              <strong style={{ fontSize: '1.1rem' }}>{agency.name}</strong>
              <div style={{ color: 'var(--text-muted)', fontSize: '0.88rem' }}>{agency.owner_name}</div>
            </div>
            {leaving ? (
              <div style={{ display: 'flex', gap: '0.4rem' }}>
                <button
                  type="button"
                  className="btn btn-danger btn-sm"
                  disabled={busy}
                  onClick={() => void run(`agency/members/${user?.id}`, { method: 'DELETE' }, dict.actionDone).then(() => setLeaving(false))}
                >
                  {dict.confirm}
                </button>
                <button type="button" className="btn btn-secondary btn-sm" onClick={() => setLeaving(false)}>{dict.cancel}</button>
              </div>
            ) : (
              <button type="button" className="btn btn-secondary btn-sm" onClick={() => setLeaving(true)}>
                <LogOut size={14} /> {dict.agencyLeave}
              </button>
            )}
          </div>
        ) : null}
        {invitations.length > 0 ? <h2 style={{ margin: 0, fontSize: '1.1rem' }}>{dict.agencyInvitations}</h2> : null}
        {invitationList}
        {!agency && invitations.length === 0 ? <div className="empty-state">{dict.agencyNone}</div> : null}
      </div>
    );
  }

  const active = agency.members.filter((m) => m.status === 'active');
  const total = (key: 'live_listings' | 'total_views' | 'inquiries' | 'open_leads' | 'closed_leads') =>
    agency.members.reduce((sum, m) => sum + m[key], 0);

  return (
    <div style={{ display: 'flex', flexDirection: 'column', gap: '1.25rem' }}>
      <div style={{ display: 'flex', alignItems: 'center', gap: '0.5rem', flexWrap: 'wrap' }}>
        {name === null ? (
          <>
            <h2 style={{ margin: 0 }}>{agency.name}</h2>
            <button type="button" className="btn btn-ghost btn-sm" aria-label={dict.agencyRename} title={dict.agencyRename} onClick={() => setName(agency.name)}>
              <Pencil size={14} />
            </button>
          </>
        ) : (
          <form
            style={{ display: 'flex', gap: '0.5rem', flexWrap: 'wrap' }}
            onSubmit={(e) => {
              e.preventDefault();
              void run('agency', { method: 'PUT', body: JSON.stringify({ name: name.trim() }) }, dict.saveChanges).then((ok) => ok && setName(null));
            }}
          >
            <input className="input" required minLength={2} maxLength={120} aria-label={dict.agencyRename} value={name} onChange={(e) => setName(e.target.value)} />
            <button type="submit" className="btn btn-primary btn-sm" disabled={busy}>{dict.saveChanges}</button>
            <button type="button" className="btn btn-secondary btn-sm" onClick={() => setName(null)}>{dict.cancel}</button>
          </form>
        )}
      </div>

      <div style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fit, minmax(150px, 1fr))', gap: '0.75rem' }}>
        {[
          [dict.agencyLiveListings, total('live_listings')],
          [dict.totalViews, total('total_views')],
          [dict.totalInquiries, total('inquiries')],
          [dict.agencyOpenLeads, total('open_leads')],
          [dict.agencyClosedLeads, total('closed_leads')],
        ].map(([label, value]) => (
          <div key={label} className="card" style={{ padding: '1rem' }}>
            <div style={{ fontSize: '0.8rem', color: 'var(--text-muted)' }}>{label}</div>
            <div style={{ fontSize: '1.5rem', fontWeight: 700 }}>{Number(value).toLocaleString()}</div>
          </div>
        ))}
      </div>

      <section className="card" style={{ padding: '1rem', overflowX: 'auto' }}>
        <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', gap: '0.75rem', flexWrap: 'wrap', marginBottom: '0.75rem' }}>
          <h3 style={{ margin: 0 }}>{dict.agencyTeam}</h3>
          <form
            style={{ display: 'flex', gap: '0.5rem', flexWrap: 'wrap' }}
            onSubmit={(e) => {
              e.preventDefault();
              void run(
                'agency/members',
                { method: 'POST', body: JSON.stringify({ email: email.trim() }) },
                dict.agencyInviteSent,
                dict.agencyInviteNotFound
              ).then((ok) => ok && setEmail(''));
            }}
          >
            <input className="input" type="email" required style={{ width: 230 }} placeholder={dict.agencyInviteEmail} aria-label={dict.agencyInviteEmail} value={email} onChange={(e) => setEmail(e.target.value)} />
            <button type="submit" className="btn btn-primary btn-sm" disabled={busy}>
              <UserPlus size={14} /> {dict.agencyInvite}
            </button>
          </form>
        </div>
        <table style={{ width: '100%', borderCollapse: 'collapse', minWidth: 720 }}>
          <thead>
            <tr style={headRow}>
              {[dict.displayName, dict.agencyLiveListings, dict.totalViews, dict.totalInquiries, dict.agencyOpenLeads, dict.agencyClosedLeads, ''].map((h, i) => (
                <th key={i} style={cell}>{h}</th>
              ))}
            </tr>
          </thead>
          <tbody>
            {agency.members.map((m) => (
              <tr key={m.user_id} style={{ borderBottom: '1px solid var(--border)' }}>
                <td style={cell}>
                  <strong>{m.display_name}</strong>{' '}
                  {m.is_owner ? <span className="badge badge-type">{dict.roleAgencyOwner}</span> : null}
                  <div style={{ fontSize: '0.8rem', color: 'var(--text-muted)' }}>{m.email}</div>
                </td>
                {m.status === 'invited' ? (
                  <td style={{ ...cell, color: 'var(--text-muted)' }} colSpan={5}>{dict.agencyInvited}</td>
                ) : (
                  [m.live_listings, m.total_views, m.inquiries, m.open_leads, m.closed_leads].map((v, i) => (
                    <td key={i} style={cell}>{v.toLocaleString()}</td>
                  ))
                )}
                <td style={cell}>
                  {!m.is_owner ? (
                    <button type="button" className="btn btn-secondary btn-sm" onClick={() => setRemoving(m)}>
                      <UserMinus size={14} /> {dict.agencyRemove}
                    </button>
                  ) : null}
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </section>

      <section className="card" style={{ padding: '1rem', overflowX: 'auto' }}>
        <h3 style={{ margin: '0 0 0.75rem' }}>{dict.agencyCustomers}</h3>
        {leads.length === 0 ? (
          <div className="empty-state">{dict.agencyNoCustomers}</div>
        ) : (
          <table style={{ width: '100%', borderCollapse: 'collapse', minWidth: 720 }}>
            <thead>
              <tr style={headRow}>
                {[dict.crmContactName, dict.crmContactPhone, dict.agencyLeadListing, dict.crmBudget, dict.agencyLeadStage, dict.agencyAssignedTo].map((h) => (
                  <th key={h} style={cell}>{h}</th>
                ))}
              </tr>
            </thead>
            <tbody>
              {leads.map(({ lead }) => (
                <tr key={lead.id} style={{ borderBottom: '1px solid var(--border)' }}>
                  <td style={{ ...cell, fontWeight: 600 }}>{lead.contact_name}</td>
                  <td style={cell}>{lead.contact_phone || '-'}</td>
                  <td style={cell}>{lead.property_name ?? '-'}</td>
                  <td style={cell}>{lead.budget ? formatPrice(lead.budget, currency, locale, exchangeRates.rates) : '-'}</td>
                  <td style={cell}>{stageLabel[lead.stage] ?? lead.stage}</td>
                  <td style={cell}>
                    <select
                      className="select"
                      aria-label={`${dict.agencyAssignedTo}: ${lead.contact_name}`}
                      style={{ width: 'auto' }}
                      disabled={busy}
                      value={lead.owner_id}
                      onChange={(e) =>
                        void run(
                          `agency/leads/${lead.id}/transfer`,
                          { method: 'POST', body: JSON.stringify({ to_user_id: e.target.value }) },
                          dict.agencyMoved
                        )
                      }
                    >
                      {active.map((m) => (
                        <option key={m.user_id} value={m.user_id}>{m.display_name}</option>
                      ))}
                    </select>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        )}
      </section>

      {removing ? (
        <div className="modal-backdrop">
          <div className="modal-card">
            <h3 style={{ marginTop: 0 }}>{dict.agencyRemove}</h3>
            <p><strong>{removing.display_name}</strong></p>
            <div style={{ display: 'flex', justifyContent: 'flex-end', gap: '0.5rem' }}>
              <button type="button" className="btn btn-secondary btn-sm" onClick={() => setRemoving(null)}>{dict.cancel}</button>
              <button
                type="button"
                className="btn btn-danger btn-sm"
                disabled={busy}
                onClick={() => void run(`agency/members/${removing.user_id}`, { method: 'DELETE' }, dict.actionDone).then(() => setRemoving(null))}
              >
                {dict.confirm}
              </button>
            </div>
          </div>
        </div>
      ) : null}
    </div>
  );
}
