'use client';

import React, { useMemo, useState } from 'react';
import Link from 'next/link';
import { Calendar, Download, Kanban, Plus, Trash2, UserPlus } from 'lucide-react';
import type { AgentLead, ApiResponse, CalendarEventItem, LeadStage, Property } from '@/lib/types';
import { apiProxy } from '@/lib/api-client';
import { formatPrice } from '@/lib/currency';
import { isProfessional } from '@/lib/roles';
import { useApp } from './AppShell';

const STAGES: LeadStage[] = ['new', 'contacted', 'viewing', 'negotiating', 'closed', 'lost'];

const STAGE_COLOR: Record<LeadStage, string> = {
  new: '#2563eb',
  contacted: '#0891b2',
  viewing: '#7c3aed',
  negotiating: '#d97706',
  closed: '#059669',
  lost: '#64748b',
};

export function CrmClient({
  initialLeads,
  initialCalendar,
  myProperties,
}: {
  initialLeads: AgentLead[];
  initialCalendar: CalendarEventItem[];
  myProperties: Property[];
}) {
  const { user, dict, currency, locale, exchangeRates, toast } = useApp();
  const canAdd = isProfessional(user);
  const [tab, setTab] = useState<'pipeline' | 'calendar'>('pipeline');
  const [leads, setLeads] = useState<AgentLead[]>(initialLeads);
  const [events] = useState<CalendarEventItem[]>(initialCalendar);
  const [addOpen, setAddOpen] = useState(false);
  const [saving, setSaving] = useState(false);

  const [contactName, setContactName] = useState('');
  const [contactPhone, setContactPhone] = useState('');
  const [contactEmail, setContactEmail] = useState('');
  const [propertyId, setPropertyId] = useState('');
  const [stage, setStage] = useState<LeadStage>('new');
  const [budget, setBudget] = useState('');
  const [nextFollowUp, setNextFollowUp] = useState('');
  const [notes, setNotes] = useState('');

  const stageLabel = (s: LeadStage): string => {
    switch (s) {
      case 'new':
        return dict.crmStageNew;
      case 'contacted':
        return dict.crmStageContacted;
      case 'viewing':
        return dict.crmStageViewing;
      case 'negotiating':
        return dict.crmStageNegotiating;
      case 'closed':
        return dict.crmStageClosed;
      default:
        return dict.crmStageLost;
    }
  };

  const grouped = useMemo(() => {
    const map: Record<LeadStage, AgentLead[]> = {
      new: [],
      contacted: [],
      viewing: [],
      negotiating: [],
      closed: [],
      lost: [],
    };
    for (const lead of leads) {
      if (map[lead.stage]) map[lead.stage].push(lead);
      else map.new.push(lead);
    }
    return map;
  }, [leads]);

  const handleCreateLead = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!contactName.trim()) return;
    setSaving(true);
    try {
      const res = await apiProxy<ApiResponse<AgentLead>>('crm/leads', {
        method: 'POST',
        body: JSON.stringify({
          contact_name: contactName.trim(),
          contact_phone: contactPhone.trim() || undefined,
          contact_email: contactEmail.trim() || undefined,
          property_id: propertyId || undefined,
          stage,
          budget: budget ? Math.max(0, Number(budget) || 0) : undefined,
          next_follow_up: nextFollowUp || undefined,
          notes: notes.trim() || undefined,
        }),
      });
      if (res?.data) {
        setLeads((prev) => [res.data, ...prev]);
      }
      setContactName('');
      setContactPhone('');
      setContactEmail('');
      setPropertyId('');
      setBudget('');
      setNextFollowUp('');
      setNotes('');
      setStage('new');
      setAddOpen(false);
      toast(dict.crmLeadAdded, 'success');
    } catch {
      toast(dict.contactError, 'error');
    } finally {
      setSaving(false);
    }
  };

  const moveStage = async (leadId: string, nextStage: LeadStage) => {
    setLeads((prev) => prev.map((l) => (l.id === leadId ? { ...l, stage: nextStage } : l)));
    try {
      const res = await apiProxy<ApiResponse<AgentLead>>(`crm/leads/${encodeURIComponent(leadId)}`, {
        method: 'PATCH',
        body: JSON.stringify({ stage: nextStage }),
      });
      if (res?.data) {
        setLeads((prev) => prev.map((l) => (l.id === leadId ? res.data : l)));
      }
    } catch {
      toast(dict.contactError, 'error');
    }
  };

  const removeLead = async (leadId: string) => {
    const prev = leads;
    setLeads((cur) => cur.filter((l) => l.id !== leadId));
    try {
      await apiProxy(`crm/leads/${encodeURIComponent(leadId)}`, { method: 'DELETE' });
    } catch {
      setLeads(prev);
      toast(dict.contactError, 'error');
    }
  };

  return (
    <div style={{ display: 'flex', flexDirection: 'column', gap: '1.15rem' }}>
      <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', gap: '0.75rem', flexWrap: 'wrap' }}>
        <div style={{ display: 'flex', gap: '0.45rem' }}>
          <button
            type="button"
            className={`btn btn-sm ${tab === 'pipeline' ? 'btn-primary' : 'btn-secondary'}`}
            onClick={() => setTab('pipeline')}
            data-testid="crm-tab-pipeline"
          >
            <Kanban size={15} /> {dict.crmTabPipeline} ({leads.length})
          </button>
          <button
            type="button"
            className={`btn btn-sm ${tab === 'calendar' ? 'btn-primary' : 'btn-secondary'}`}
            onClick={() => setTab('calendar')}
            data-testid="crm-tab-calendar"
          >
            <Calendar size={15} /> {dict.crmTabCalendar} ({events.length})
          </button>
        </div>
        <div style={{ display: 'flex', gap: '0.45rem', flexWrap: 'wrap' }}>
          <a
            href="/api/proxy/crm/calendar.ics"
            download="bf-property-calendar.ics"
            className="btn btn-secondary btn-sm"
            data-testid="crm-export-ics"
          >
            <Download size={14} /> {dict.crmExportIcs}
          </a>
          {canAdd ? (
            <button type="button" className="btn btn-primary btn-sm" onClick={() => setAddOpen((v) => !v)}>
              <Plus size={14} /> {dict.crmAddLead}
            </button>
          ) : null}
        </div>
      </div>

      {!canAdd ? (
        <div className="card" style={{ padding: '1rem', display: 'flex', justifyContent: 'space-between', alignItems: 'center', gap: '0.75rem', flexWrap: 'wrap' }}>
          <span>{dict.crmAgentsOnly}</span>
          <Link href="/profile" className="btn btn-primary btn-sm">{dict.applyTitle}</Link>
        </div>
      ) : null}

      {addOpen ? (
        <form
          className="card"
          onSubmit={handleCreateLead}
          style={{ padding: '1.15rem', display: 'grid', gridTemplateColumns: 'repeat(auto-fit, minmax(210px, 1fr))', gap: '0.8rem' }}
        >
          <label className="field">
            <span className="field-label">{dict.crmContactName} *</span>
            <input className="input" required value={contactName} onChange={(e) => setContactName(e.target.value)} />
          </label>
          <label className="field">
            <span className="field-label">{dict.crmContactPhone}</span>
            <input className="input" value={contactPhone} onChange={(e) => setContactPhone(e.target.value)} />
          </label>
          <label className="field">
            <span className="field-label">{dict.crmContactEmail}</span>
            <input type="email" className="input" value={contactEmail} onChange={(e) => setContactEmail(e.target.value)} />
          </label>
          <label className="field">
            <span className="field-label">{dict.crmBudget}</span>
            <input type="number" min={0} className="input" value={budget} onChange={(e) => setBudget(e.target.value)} />
          </label>
          <label className="field">
            <span className="field-label">{dict.navProperties}</span>
            <select className="select" value={propertyId} onChange={(e) => setPropertyId(e.target.value)}>
              <option value="">—</option>
              {myProperties.map((p) => (
                <option key={p.id} value={p.id}>{p.name}</option>
              ))}
            </select>
          </label>
          <label className="field">
            <span className="field-label">Stage</span>
            <select className="select" value={stage} onChange={(e) => setStage(e.target.value as LeadStage)}>
              {STAGES.map((s) => (
                <option key={s} value={s}>{stageLabel(s)}</option>
              ))}
            </select>
          </label>
          <label className="field">
            <span className="field-label">{dict.crmFollowUpDate}</span>
            <input type="date" className="input" value={nextFollowUp} onChange={(e) => setNextFollowUp(e.target.value)} />
          </label>
          <label className="field" style={{ gridColumn: '1 / -1' }}>
            <span className="field-label">{dict.crmNotes}</span>
            <textarea className="textarea" rows={2} value={notes} onChange={(e) => setNotes(e.target.value)} />
          </label>
          <div style={{ gridColumn: '1 / -1', display: 'flex', justifyContent: 'flex-end', gap: '0.5rem' }}>
            <button type="button" className="btn btn-secondary btn-sm" onClick={() => setAddOpen(false)}>{dict.cancel}</button>
            <button type="submit" className="btn btn-primary btn-sm" disabled={saving}>
              <UserPlus size={14} /> {saving ? dict.loading : dict.crmSaveLead}
            </button>
          </div>
        </form>
      ) : null}

      {tab === 'pipeline' ? (
        <div
          style={{
            display: 'grid',
            gridTemplateColumns: 'repeat(auto-fit, minmax(260px, 1fr))',
            gap: '0.85rem',
            alignItems: 'start',
          }}
          data-testid="crm-pipeline-board"
        >
          {STAGES.map((col) => (
            <div
              key={col}
              className="card"
              style={{ padding: '0.8rem', display: 'flex', flexDirection: 'column', gap: '0.65rem', minHeight: 160 }}
            >
              <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between' }}>
                <strong style={{ display: 'inline-flex', alignItems: 'center', gap: '0.4rem', fontSize: '0.9rem' }}>
                  <span style={{ width: 9, height: 9, borderRadius: 999, background: STAGE_COLOR[col] }} />
                  {stageLabel(col)}
                </strong>
                <span className="badge" style={{ background: 'var(--surface-alt)', color: 'var(--text-muted)' }}>
                  {grouped[col].length}
                </span>
              </div>

              {grouped[col].map((lead) => (
                <div
                  key={lead.id}
                  style={{
                    border: '1px solid var(--border)',
                    borderRadius: 10,
                    padding: '0.65rem',
                    display: 'flex',
                    flexDirection: 'column',
                    gap: '0.35rem',
                    background: 'var(--surface-alt)',
                    fontSize: '0.82rem',
                  }}
                >
                  <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'flex-start', gap: 4 }}>
                    <strong style={{ fontSize: '0.88rem' }}>{lead.contact_name}</strong>
                    <button
                      type="button"
                      className="btn btn-ghost btn-sm"
                      aria-label="Delete lead"
                      style={{ padding: 2, color: '#dc2626' }}
                      onClick={() => void removeLead(lead.id)}
                    >
                      <Trash2 size={13} />
                    </button>
                  </div>
                  {lead.property_name && lead.property_slug ? (
                    <Link href={`/properties/${encodeURIComponent(lead.property_slug)}`} style={{ color: 'var(--primary)', fontWeight: 600 }}>
                      {lead.property_name}
                    </Link>
                  ) : null}
                  {lead.budget ? (
                    <span style={{ color: '#059669', fontWeight: 700 }}>
                      {formatPrice(lead.budget, currency, locale, exchangeRates.rates)}
                    </span>
                  ) : null}
                  {lead.contact_phone ? <span style={{ color: 'var(--text-muted)' }}>{lead.contact_phone}</span> : null}
                  {lead.notes ? <span style={{ color: 'var(--text-subtle)' }}>{lead.notes}</span> : null}
                  {lead.next_follow_up ? (
                    <span style={{ fontSize: '0.75rem', color: 'var(--primary)' }}>
                      {dict.crmFollowUpDate}: {lead.next_follow_up}
                    </span>
                  ) : null}
                  <select
                    aria-label="Move stage"
                    className="select"
                    style={{ marginTop: 4, padding: '0.25rem 0.45rem', fontSize: '0.78rem' }}
                    value={lead.stage}
                    onChange={(e) => void moveStage(lead.id, e.target.value as LeadStage)}
                  >
                    {STAGES.map((s) => (
                      <option key={s} value={s}>{stageLabel(s)}</option>
                    ))}
                  </select>
                </div>
              ))}
            </div>
          ))}
        </div>
      ) : (
        <div className="card" style={{ padding: '1rem', display: 'flex', flexDirection: 'column', gap: '0.65rem' }} data-testid="crm-calendar-list">
          {events.length === 0 ? (
            <div className="empty-state">{dict.crmCalendarEmpty}</div>
          ) : (
            events.map((ev) => (
              <div
                key={ev.id}
                style={{
                  display: 'flex',
                  justifyContent: 'space-between',
                  alignItems: 'center',
                  gap: '0.85rem',
                  flexWrap: 'wrap',
                  padding: '0.75rem 0.9rem',
                  borderRadius: 10,
                  border: '1px solid var(--border)',
                }}
              >
                <div style={{ display: 'flex', flexDirection: 'column', gap: '0.15rem' }}>
                  <strong>{ev.title}</strong>
                  <span style={{ fontSize: '0.82rem', color: 'var(--text-muted)' }}>
                    {ev.counterparty_name} {ev.note ? `· ${ev.note}` : ''}
                  </span>
                </div>
                <div style={{ textAlign: 'right' }}>
                  <div style={{ fontWeight: 700, color: 'var(--primary)', fontSize: '0.9rem' }}>
                    {ev.date} · {ev.time_label}
                  </div>
                  <span className="badge" style={{ background: 'var(--surface-alt)', color: 'var(--text-muted)' }}>
                    {ev.source} · {ev.status}
                  </span>
                </div>
              </div>
            ))
          )}
        </div>
      )}
    </div>
  );
}
