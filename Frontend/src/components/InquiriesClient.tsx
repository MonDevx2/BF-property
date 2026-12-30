'use client';

import React, { useState } from 'react';
import Link from 'next/link';
import { Calendar, CheckCircle2, MessageSquare, Send, XCircle } from 'lucide-react';
import type { ApiResponse, InquiryReply, InquiryThreadSummary, MyInquiriesResponse } from '@/lib/types';
import { useApp } from './AppShell';
import { apiProxy } from '@/lib/api-client';

export function InquiriesClient({ initial }: { initial: MyInquiriesResponse }) {
  const { dict, toast } = useApp();
  const [tab, setTab] = useState<'received' | 'sent'>('received');
  const [data, setData] = useState(initial);
  const [activeId, setActiveId] = useState<string | null>(null);
  const [replies, setReplies] = useState<Record<string, InquiryReply[]>>({});
  const [draft, setDraft] = useState('');
  const [busy, setBusy] = useState(false);

  const list = tab === 'received' ? data.received : data.sent;

  const statusBadge = (st?: string) => {
    switch (st) {
      case 'confirmed':
        return <span className="badge" style={{ background: '#059669', color: '#fff' }}>{dict.apptConfirmed}</span>;
      case 'declined':
        return <span className="badge" style={{ background: '#dc2626', color: '#fff' }}>{dict.apptDeclined}</span>;
      case 'completed':
        return <span className="badge badge-type">{dict.apptCompleted}</span>;
      default:
        return <span className="badge" style={{ background: '#d97706', color: '#fff' }}>{dict.apptPending}</span>;
    }
  };

  const toggleThread = async (inq: InquiryThreadSummary) => {
    if (activeId === inq.id) {
      setActiveId(null);
      return;
    }
    setActiveId(inq.id);
    if (!replies[inq.id]) {
      try {
        const res = await apiProxy<ApiResponse<InquiryReply[]>>(`inquiries/${inq.id}/replies`);
        setReplies((prev) => ({ ...prev, [inq.id]: res.data }));
      } catch {
        toast(dict.contactError, 'error');
      }
    }
  };

  const sendReply = async (inqId: string) => {
    if (!draft.trim()) return;
    setBusy(true);
    try {
      const res = await apiProxy<ApiResponse<InquiryReply>>(`inquiries/${inqId}/replies`, {
        method: 'POST',
        body: JSON.stringify({ message: draft.trim() }),
      });
      setReplies((prev) => ({ ...prev, [inqId]: [...(prev[inqId] ?? []), res.data] }));
      setData((prev) => ({
        received: prev.received.map((i) => (i.id === inqId ? { ...i, reply_count: i.reply_count + 1 } : i)),
        sent: prev.sent.map((i) => (i.id === inqId ? { ...i, reply_count: i.reply_count + 1 } : i)),
      }));
      setDraft('');
    } catch {
      toast(dict.contactError, 'error');
    } finally {
      setBusy(false);
    }
  };

  const updateAppt = async (inqId: string, nextStatus: 'confirmed' | 'declined' | 'completed') => {
    try {
      await apiProxy(`inquiries/${inqId}/appointment`, {
        method: 'PATCH',
        body: JSON.stringify({ appointment_status: nextStatus }),
      });
      setData((prev) => ({
        received: prev.received.map((i) => (i.id === inqId ? { ...i, appointment_status: nextStatus } : i)),
        sent: prev.sent.map((i) => (i.id === inqId ? { ...i, appointment_status: nextStatus } : i)),
      }));
      toast(dict.saveChanges, 'success');
    } catch {
      toast(dict.contactError, 'error');
    }
  };

  return (
    <div>
      <div style={{ display: 'flex', gap: '0.5rem', marginBottom: '1rem', flexWrap: 'wrap' }}>
        <button
          type="button"
          className={`btn btn-sm ${tab === 'received' ? 'btn-primary' : 'btn-secondary'}`}
          onClick={() => setTab('received')}
        >
          {dict.tabReceived} ({data.received.length})
        </button>
        <button
          type="button"
          className={`btn btn-sm ${tab === 'sent' ? 'btn-primary' : 'btn-secondary'}`}
          onClick={() => setTab('sent')}
        >
          {dict.tabSent} ({data.sent.length})
        </button>
      </div>

      {list.length === 0 ? (
        <div className="empty-state">{dict.noInquiries}</div>
      ) : (
        <div style={{ display: 'flex', flexDirection: 'column', gap: '0.85rem' }}>
          {list.map((inq) => {
            const isOpen = activeId === inq.id;
            const thread = replies[inq.id] ?? [];
            return (
              <div key={inq.id} className="card" style={{ padding: '1.1rem', display: 'flex', flexDirection: 'column', gap: '0.65rem' }}>
                <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'flex-start', gap: '0.75rem', flexWrap: 'wrap' }}>
                  <div>
                    <Link href={`/properties/${inq.property_slug}`} style={{ fontWeight: 700, fontSize: '1.02rem' }}>
                      {inq.property_name}
                    </Link>
                    <div style={{ fontSize: '0.85rem', color: 'var(--text-muted)' }}>
                      {inq.name} · {inq.email} · {inq.phone}
                    </div>
                  </div>
                  {statusBadge(inq.appointment_status)}
                </div>

                {inq.preferred_date ? (
                  <div style={{ display: 'inline-flex', alignItems: 'center', gap: 6, fontSize: '0.86rem', color: 'var(--primary)', fontWeight: 600 }}>
                    <Calendar size={14} /> {inq.preferred_date} {inq.preferred_time ? `· ${inq.preferred_time}` : ''}
                  </div>
                ) : null}

                {inq.message ? <p style={{ margin: 0 }}>{inq.message}</p> : null}

                <div style={{ display: 'flex', gap: '0.5rem', flexWrap: 'wrap', alignItems: 'center' }}>
                  <button type="button" className="btn btn-secondary btn-sm" onClick={() => void toggleThread(inq)}>
                    <MessageSquare size={14} /> {isOpen ? dict.cancel : `${dict.sendReply} (${inq.reply_count})`}
                  </button>
                  {tab === 'received' && inq.appointment_status !== 'confirmed' ? (
                    <button type="button" className="btn btn-primary btn-sm" onClick={() => void updateAppt(inq.id, 'confirmed')}>
                      <CheckCircle2 size={14} /> {dict.confirmViewing}
                    </button>
                  ) : null}
                  {tab === 'received' && inq.appointment_status === 'pending' ? (
                    <button type="button" className="btn btn-danger btn-sm" onClick={() => void updateAppt(inq.id, 'declined')}>
                      <XCircle size={14} /> {dict.declineViewing}
                    </button>
                  ) : null}
                </div>

                {isOpen ? (
                  <div style={{ marginTop: '0.5rem', padding: '0.85rem', background: 'var(--surface-alt)', borderRadius: 10, display: 'flex', flexDirection: 'column', gap: '0.6rem' }}>
                    {thread.length === 0 ? (
                      <div style={{ fontSize: '0.84rem', color: 'var(--text-muted)' }}>{dict.noInquiries}</div>
                    ) : (
                      thread.map((r) => (
                        <div key={r.id} style={{ padding: '0.55rem 0.75rem', background: 'var(--surface)', borderRadius: 8, border: '1px solid var(--border)' }}>
                          <div style={{ fontSize: '0.78rem', fontWeight: 700, color: r.sender_role === 'owner' ? 'var(--primary)' : 'var(--text)' }}>
                            {r.sender_name} ({r.sender_role})
                          </div>
                          <div style={{ marginTop: 2, fontSize: '0.9rem' }}>{r.message}</div>
                        </div>
                      ))
                    )}
                    <div style={{ display: 'flex', gap: '0.5rem' }}>
                      <input
                        className="input"
                        placeholder={dict.replyPlaceholder}
                        value={draft}
                        onChange={(e) => setDraft(e.target.value)}
                      />
                      <button type="button" className="btn btn-primary btn-sm" disabled={busy} onClick={() => void sendReply(inq.id)}>
                        <Send size={14} /> {dict.sendReply}
                      </button>
                    </div>
                  </div>
                ) : null}
              </div>
            );
          })}
        </div>
      )}
    </div>
  );
}
