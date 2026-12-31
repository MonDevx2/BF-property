'use client';

import React, { useEffect, useState } from 'react';
import Link from 'next/link';
import { BadgeCheck, Ban, Landmark, Pencil, Plus, Sparkles, Trash2 } from 'lucide-react';
import type {
  AdminOverview,
  AdminPropertyItem,
  AdminReportItem,
  AdminUserItem,
  ApiResponse,
  BankInterestRate,
  ChatReportItem,
  PaginatedResponse,
  SystemStatus,
  UserRole,
} from '@/lib/types';
import { isStaff, roleLabel, USER_ROLES } from '@/lib/roles';
import { BoostOrdersAdmin } from './BoostOrdersAdmin';
import { ReviewQueue } from './ReviewQueue';
import { RoleApplicationsAdmin } from './RoleApplicationsAdmin';
import { useApp } from './AppShell';
import { apiProxy, ClientApiError } from '@/lib/api-client';

type TabKey = 'overview' | 'review' | 'applications' | 'properties' | 'reports' | 'chatReports' | 'users' | 'boosts' | 'bankRates' | 'settings';

const EMPTY_BANK_FORM = {
  code: '',
  name_th: '',
  name_en: '',
  brand_color: '#1E4598',
  mrr_rate: '7.00',
  promo_rate_3y: '3.10',
  effective_rate: '4.95',
  max_ltv_percent: '90',
  max_term_years: '30',
  note_th: '',
  note_en: '',
  is_active: true,
  sort_order: '10',
};

export function AdminClient({
  initialOverview,
  initialStatus,
  hrmConnected = false,
}: {
  initialOverview: AdminOverview;
  initialStatus: SystemStatus;
  hrmConnected?: boolean;
}) {
  const { user, dict, toast, locale, boostPrice } = useApp();
  const [tab, setTab] = useState<TabKey>(initialOverview.pending_reviews > 0 ? 'review' : 'overview');
  const [overview, setOverview] = useState(initialOverview);
  const [properties, setProperties] = useState<AdminPropertyItem[]>([]);
  const [reports, setReports] = useState<AdminReportItem[]>([]);
  const [chatReports, setChatReports] = useState<ChatReportItem[]>([]);
  const [users, setUsers] = useState<AdminUserItem[]>([]);
  const [bankRates, setBankRates] = useState<BankInterestRate[]>([]);
  const [bankFormOpen, setBankFormOpen] = useState(false);
  const [editingBankId, setEditingBankId] = useState<string | null>(null);
  const [bankForm, setBankForm] = useState(EMPTY_BANK_FORM);
  const [maintenance, setMaintenance] = useState(initialStatus.maintenance);
  const [annActive, setAnnActive] = useState(initialStatus.announcement.active);
  const [annText, setAnnText] = useState(initialStatus.announcement.text ?? '');
  const [search, setSearch] = useState('');
  const [suspending, setSuspending] = useState<AdminUserItem | null>(null);
  const [suspendDays, setSuspendDays] = useState('7');
  const [suspendReason, setSuspendReason] = useState('');
  const [takingDown, setTakingDown] = useState<AdminPropertyItem | null>(null);
  const [takeDownNote, setTakeDownNote] = useState('');
  const isAdmin = user?.role === 'admin';

  const loadTab = async (t: TabKey) => {
    try {
      if (t === 'overview') {
        const res = await apiProxy<ApiResponse<AdminOverview>>('admin/overview');
        setOverview(res.data);
      } else if (t === 'properties') {
        const res = await apiProxy<PaginatedResponse<AdminPropertyItem>>(
          `admin/properties?limit=50${search ? `&search=${encodeURIComponent(search)}` : ''}`
        );
        setProperties(res.data);
      } else if (t === 'reports') {
        const res = await apiProxy<ApiResponse<AdminReportItem[]>>('admin/reports');
        setReports(res.data);
      } else if (t === 'chatReports') {
        const res = await apiProxy<ApiResponse<ChatReportItem[]>>('admin/chat-reports');
        setChatReports(res.data);
      } else if (t === 'users') {
        const res = await apiProxy<PaginatedResponse<AdminUserItem>>(
          `admin/users?limit=50${search ? `&search=${encodeURIComponent(search)}` : ''}`
        );
        setUsers(res.data);
      } else if (t === 'bankRates') {
        const res = await apiProxy<ApiResponse<BankInterestRate[]>>('admin/bank-rates');
        setBankRates(res.data);
      }
    } catch {
      toast(dict.contactError, 'error');
    }
  };

  useEffect(() => {
    if (tab !== 'settings' && tab !== 'review' && tab !== 'applications') void loadTab(tab);
  }, [tab]);

  const toggleVerify = async (p: AdminPropertyItem) => {
    try {
      const res = await apiProxy<ApiResponse<AdminPropertyItem>>(`admin/properties/${p.id}/verify`, {
        method: 'PATCH',
        body: JSON.stringify({ is_verified: !p.is_verified }),
      });
      setProperties((prev) => prev.map((row) => (row.id === p.id ? res.data : row)));
      toast(dict.saveChanges, 'success');
    } catch {
      toast(dict.contactError, 'error');
    }
  };

  const toggleFeature = async (p: AdminPropertyItem) => {
    try {
      const res = await apiProxy<ApiResponse<AdminPropertyItem>>(`admin/properties/${p.id}/feature`, {
        method: 'PATCH',
        body: JSON.stringify({ is_featured: !p.is_featured, days: 30 }),
      });
      setProperties((prev) => prev.map((row) => (row.id === p.id ? res.data : row)));
      toast(dict.saveChanges, 'success');
    } catch {
      toast(dict.contactError, 'error');
    }
  };

  const deleteProp = async (id: string) => {
    try {
      await apiProxy(`admin/properties/${id}`, { method: 'DELETE' });
      setProperties((prev) => prev.filter((row) => row.id !== id));
      toast(dict.deleteListing, 'success');
    } catch {
      toast(dict.contactError, 'error');
    }
  };

  const updateReport = async (id: string, status: 'resolved' | 'dismissed' | 'reviewed') => {
    try {
      await apiProxy(`admin/reports/${id}`, {
        method: 'PATCH',
        body: JSON.stringify({ status }),
      });
      setReports((prev) => prev.map((r) => (r.id === id ? { ...r, status } : r)));
      toast(dict.saveChanges, 'success');
    } catch {
      toast(dict.contactError, 'error');
    }
  };

  const updateChatReport = async (id: string, status: 'resolved' | 'dismissed' | 'reviewed') => {
    try {
      await apiProxy(`admin/chat-reports/${id}`, {
        method: 'PATCH',
        body: JSON.stringify({ status }),
      });
      setChatReports((prev) => prev.map((r) => (r.id === id ? { ...r, status } : r)));
      toast(dict.saveChanges, 'success');
    } catch {
      toast(dict.contactError, 'error');
    }
  };

  const changeRole = async (u: AdminUserItem, role: UserRole) => {
    try {
      const res = await apiProxy<ApiResponse<AdminUserItem>>(`admin/users/${u.id}/role`, {
        method: 'PATCH',
        body: JSON.stringify({ role }),
      });
      setUsers((prev) => prev.map((row) => (row.id === u.id ? res.data : row)));
      toast(dict.saveChanges, 'success');
    } catch {
      toast(dict.contactError, 'error');
    }
  };

  const suspend = async (u: AdminUserItem, days: number, reason: string) => {
    try {
      const res = await apiProxy<ApiResponse<AdminUserItem>>(`admin/users/${u.id}/suspend`, {
        method: 'PATCH',
        body: JSON.stringify({ days, reason: reason.trim() || null }),
      });
      setUsers((prev) => prev.map((row) => (row.id === u.id ? res.data : row)));
      setSuspending(null);
      setSuspendReason('');
      toast(dict.actionDone, 'success');
    } catch (err) {
      toast(err instanceof Error ? err.message : dict.contactError, 'error');
    }
  };

  const takeDown = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!takingDown) return;
    try {
      const res = await apiProxy<ApiResponse<AdminPropertyItem>>(`admin/properties/${takingDown.id}/review`, {
        method: 'PATCH',
        body: JSON.stringify({ approve: false, note: takeDownNote.trim() }),
      });
      setProperties((prev) => prev.map((row) => (row.id === res.data.id ? res.data : row)));
      setTakingDown(null);
      setTakeDownNote('');
      toast(dict.actionDone, 'success');
    } catch (err) {
      toast(err instanceof Error ? err.message : dict.contactError, 'error');
    }
  };

  const toggleVerifyAgent = async (u: AdminUserItem) => {
    try {
      const res = await apiProxy<ApiResponse<AdminUserItem>>(`admin/users/${u.id}/verify-agent`, {
        method: 'PATCH',
        body: JSON.stringify({ is_verified_agent: !u.is_verified_agent }),
      });
      setUsers((prev) => prev.map((row) => (row.id === u.id ? res.data : row)));
      toast(dict.saveChanges, 'success');
    } catch {
      toast(dict.contactError, 'error');
    }
  };

  const openNewBank = () => {
    setEditingBankId(null);
    setBankForm(EMPTY_BANK_FORM);
    setBankFormOpen(true);
  };

  const openEditBank = (b: BankInterestRate) => {
    setEditingBankId(b.id);
    setBankForm({
      code: b.code,
      name_th: b.name_th,
      name_en: b.name_en,
      brand_color: b.brand_color,
      mrr_rate: String(b.mrr_rate),
      promo_rate_3y: String(b.promo_rate_3y),
      effective_rate: String(b.effective_rate),
      max_ltv_percent: String(b.max_ltv_percent),
      max_term_years: String(b.max_term_years),
      note_th: b.note_th,
      note_en: b.note_en,
      is_active: b.is_active,
      sort_order: String(b.sort_order),
    });
    setBankFormOpen(true);
  };

  const saveBankRate = async (e: React.FormEvent) => {
    e.preventDefault();
    const payload = {
      code: bankForm.code.trim().toUpperCase(),
      name_th: bankForm.name_th.trim(),
      name_en: bankForm.name_en.trim(),
      brand_color: bankForm.brand_color.trim() || '#1E4598',
      mrr_rate: Number(bankForm.mrr_rate),
      promo_rate_3y: Number(bankForm.promo_rate_3y),
      effective_rate: Number(bankForm.effective_rate),
      max_ltv_percent: Math.round(Number(bankForm.max_ltv_percent)),
      max_term_years: Math.round(Number(bankForm.max_term_years)),
      note_th: bankForm.note_th.trim(),
      note_en: bankForm.note_en.trim(),
      is_active: bankForm.is_active,
      sort_order: Math.round(Number(bankForm.sort_order) || 50),
    };
    try {
      if (editingBankId) {
        const res = await apiProxy<ApiResponse<BankInterestRate>>(`admin/bank-rates/${editingBankId}`, {
          method: 'PUT',
          body: JSON.stringify(payload),
        });
        setBankRates((prev) => prev.map((r) => (r.id === editingBankId ? res.data : r)).sort((a, b) => a.sort_order - b.sort_order));
      } else {
        const res = await apiProxy<ApiResponse<BankInterestRate>>('admin/bank-rates', {
          method: 'POST',
          body: JSON.stringify(payload),
        });
        setBankRates((prev) => [...prev, res.data].sort((a, b) => a.sort_order - b.sort_order));
      }
      setBankFormOpen(false);
      setEditingBankId(null);
      toast(dict.saveChanges, 'success');
    } catch (err) {
      toast(err instanceof Error ? err.message : dict.contactError, 'error');
    }
  };

  const toggleBankActive = async (b: BankInterestRate) => {
    try {
      const res = await apiProxy<ApiResponse<BankInterestRate>>(`admin/bank-rates/${b.id}`, {
        method: 'PUT',
        body: JSON.stringify({
          code: b.code,
          name_th: b.name_th,
          name_en: b.name_en,
          brand_color: b.brand_color,
          mrr_rate: b.mrr_rate,
          promo_rate_3y: b.promo_rate_3y,
          effective_rate: b.effective_rate,
          max_ltv_percent: b.max_ltv_percent,
          max_term_years: b.max_term_years,
          note_th: b.note_th,
          note_en: b.note_en,
          is_active: !b.is_active,
          sort_order: b.sort_order,
        }),
      });
      setBankRates((prev) => prev.map((r) => (r.id === b.id ? res.data : r)));
      toast(dict.saveChanges, 'success');
    } catch {
      toast(dict.contactError, 'error');
    }
  };

  const deleteBankRate = async (id: string) => {
    try {
      await apiProxy(`admin/bank-rates/${id}`, { method: 'DELETE' });
      setBankRates((prev) => prev.filter((r) => r.id !== id));
      toast(dict.deleteListing, 'success');
    } catch {
      toast(dict.contactError, 'error');
    }
  };

  const saveSettings = async (e: React.FormEvent) => {
    e.preventDefault();
    try {
      await apiProxy('admin/system/settings', {
        method: 'PUT',
        body: JSON.stringify({
          maintenance,
          announcement_active: annActive,
          announcement_text: annText.trim() || null,
        }),
      });
      toast(dict.saveChanges, 'success');
    } catch {
      toast(dict.contactError, 'error');
    }
  };

  const linkHrm = async (u: AdminUserItem) => {
    try {
      await apiProxy(`admin/users/${u.id}/link-hrm`, { method: 'POST' });
      toast(dict.actionDone, 'success');
      await loadTab('users');
    } catch (err) {
      const status = err instanceof ClientApiError ? err.status : 0;
      if (status === 400) toast(dict.linkHrmLastAdmin, 'error');
      else if (status === 404) toast(dict.linkHrmNobody, 'error');
      else toast(dict.staffSignInDown, 'error');
    }
  };

  const tabs: Array<{ key: TabKey; label: string }> = [
    { key: 'overview', label: dict.adminOverview },
    { key: 'review', label: `${dict.adminReviewTab} (${overview.pending_reviews})` },
    { key: 'properties', label: dict.adminProperties },
    { key: 'reports', label: `${dict.adminReports} (${overview.open_reports})` },
    { key: 'chatReports', label: dict.adminChatReports },
    { key: 'users', label: dict.adminUsers },
    // Moderators review and suspend; roles and settings are for admins
    ...(isAdmin
      ? ([
          { key: 'applications', label: `${dict.adminApplicationsTab} (${overview.pending_applications})` },
          // Slips that came before boosts became free again still need an answer
          ...(boostPrice || overview.pending_boosts > 0
            ? [{ key: 'boosts' as const, label: `${dict.adminBoostsTab} (${overview.pending_boosts})` }]
            : []),
          { key: 'bankRates', label: dict.adminBankRates },
          { key: 'settings', label: dict.adminSettings },
        ] satisfies Array<{ key: TabKey; label: string }>)
      : []),
  ];

  return (
    <div>
      <div style={{ display: 'flex', gap: '0.5rem', flexWrap: 'wrap', marginBottom: '1.25rem' }}>
        {tabs.map((t) => (
          <button
            key={t.key}
            type="button"
            className={`btn btn-sm ${tab === t.key ? 'btn-primary' : 'btn-secondary'}`}
            onClick={() => setTab(t.key)}
          >
            {t.label}
          </button>
        ))}
      </div>

      {tab === 'overview' ? (
        <div style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fit, minmax(180px, 1fr))', gap: '1rem' }}>
          {[
            { label: dict.adminUsers, val: `${overview.total_users} (${overview.verified_users} verified)` },
            { label: dict.totalListings, val: overview.total_properties },
            { label: dict.intentSale, val: overview.sale_properties },
            { label: dict.intentRent, val: overview.rent_properties },
            { label: dict.verifiedBadge, val: overview.verified_properties },
            { label: dict.adminReviewTab, val: overview.pending_reviews },
            { label: dict.adminReports, val: overview.open_reports },
            { label: dict.totalInquiries, val: overview.total_inquiries },
            { label: dict.pendingViewings, val: overview.pending_appointments },
          ].map((k) => (
            <div key={k.label} className="card" style={{ padding: '1rem' }}>
              <div style={{ fontSize: '0.8rem', color: 'var(--text-muted)' }}>{k.label}</div>
              <div style={{ fontSize: '1.5rem', fontWeight: 700, marginTop: 4 }}>{k.val}</div>
            </div>
          ))}
        </div>
      ) : null}

      {tab === 'review' ? (
        <ReviewQueue onCountChange={(n) => setOverview((prev) => ({ ...prev, pending_reviews: n }))} />
      ) : null}

      {tab === 'applications' ? (
        <RoleApplicationsAdmin onCountChange={(n) => setOverview((prev) => ({ ...prev, pending_applications: n }))} />
      ) : null}

      {tab === 'boosts' ? (
        <BoostOrdersAdmin onCountChange={(n) => setOverview((prev) => ({ ...prev, pending_boosts: n }))} />
      ) : null}

      {tab === 'properties' ? (
        <div className="card" style={{ padding: '1rem', overflowX: 'auto' }}>
          <div style={{ display: 'flex', gap: '0.5rem', marginBottom: '0.75rem' }}>
            <input className="input" style={{ maxWidth: 280 }} placeholder={dict.searchKeywordPlaceholder} value={search} onChange={(e) => setSearch(e.target.value)} />
            <button type="button" className="btn btn-secondary btn-sm" onClick={() => void loadTab('properties')}>{dict.searchButton}</button>
          </div>
          <table style={{ width: '100%', borderCollapse: 'collapse', minWidth: 760 }}>
            <thead>
              <tr style={{ textAlign: 'left', borderBottom: '1px solid var(--border)' }}>
                <th style={{ padding: '0.6rem' }}>{dict.listingTitle}</th>
                <th style={{ padding: '0.6rem' }}>{dict.intentAll}</th>
                <th style={{ padding: '0.6rem' }}>{dict.searchProvinceLabel}</th>
                <th style={{ padding: '0.6rem' }}>{dict.verifiedBadge}</th>
                <th style={{ padding: '0.6rem' }}>{dict.featuredBadge}</th>
                <th style={{ padding: '0.6rem' }}>{dict.adminReports}</th>
                <th style={{ padding: '0.6rem' }} />
              </tr>
            </thead>
            <tbody>
              {properties.map((p) => (
                <tr key={p.id} style={{ borderBottom: '1px solid var(--border)' }}>
                  <td style={{ padding: '0.6rem' }}>
                    <Link href={`/properties/${p.slug}`} style={{ fontWeight: 600 }}>{p.name}</Link>
                    <div style={{ fontSize: '0.78rem', color: 'var(--text-muted)' }}>{p.owner_email}</div>
                    {p.review_status !== 'approved' ? (
                      <span className="badge" style={{ background: p.review_status === 'pending' ? '#d97706' : '#dc2626', color: '#fff' }}>
                        {p.review_status === 'pending' ? dict.reviewPending : dict.reviewRejected}
                      </span>
                    ) : null}
                  </td>
                  <td style={{ padding: '0.6rem' }}>{p.listing_intent}</td>
                  <td style={{ padding: '0.6rem' }}>{p.province}</td>
                  <td style={{ padding: '0.6rem' }}>
                    <button type="button" className={`btn btn-sm ${p.is_verified ? 'btn-primary' : 'btn-secondary'}`} onClick={() => void toggleVerify(p)}>
                      <BadgeCheck size={14} /> {p.is_verified ? dict.verifiedBadge : dict.toggleVerified}
                    </button>
                  </td>
                  <td style={{ padding: '0.6rem' }}>
                    <button type="button" className={`btn btn-sm ${p.is_featured ? 'btn-accent' : 'btn-secondary'}`} disabled={!isAdmin} onClick={() => void toggleFeature(p)}>
                      <Sparkles size={14} /> {p.is_featured ? dict.featuredBadge : dict.toggleFeatured}
                    </button>
                  </td>
                  <td style={{ padding: '0.6rem' }}>{p.open_reports}</td>
                  <td style={{ padding: '0.6rem' }}>
                    <div style={{ display: 'flex', gap: '0.4rem' }}>
                      {p.review_status === 'approved' ? (
                        <button type="button" className="btn btn-secondary btn-sm" onClick={() => setTakingDown(p)}>
                          {dict.reviewTakeDown}
                        </button>
                      ) : null}
                      {isAdmin ? (
                        <button type="button" className="btn btn-danger btn-sm" aria-label={dict.deleteListing} onClick={() => void deleteProp(p.id)}>
                          <Trash2 size={14} />
                        </button>
                      ) : null}
                    </div>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      ) : null}

      {tab === 'reports' ? (
        <div style={{ display: 'flex', flexDirection: 'column', gap: '0.75rem' }}>
          {reports.length === 0 ? (
            <div className="empty-state">{dict.emptyNotifications}</div>
          ) : (
            reports.map((r) => (
              <div key={r.id} className="card" style={{ padding: '1rem', display: 'flex', justifyContent: 'space-between', alignItems: 'flex-start', gap: '0.75rem', flexWrap: 'wrap' }}>
                <div>
                  <Link href={`/properties/${r.property_slug}`} style={{ fontWeight: 700 }}>{r.property_name}</Link>
                  <div style={{ fontSize: '0.85rem', color: 'var(--text-muted)' }}>
                    Reason: <strong>{r.reason}</strong> · Status: <strong>{r.status}</strong>
                  </div>
                  {r.details ? <p style={{ margin: '0.35rem 0 0' }}>{r.details}</p> : null}
                </div>
                <div style={{ display: 'flex', gap: '0.4rem' }}>
                  <button type="button" className="btn btn-primary btn-sm" onClick={() => void updateReport(r.id, 'resolved')}>Resolve</button>
                  <button type="button" className="btn btn-secondary btn-sm" onClick={() => void updateReport(r.id, 'dismissed')}>Dismiss</button>
                </div>
              </div>
            ))
          )}
        </div>
      ) : null}

      {tab === 'chatReports' ? (
        <div style={{ display: 'flex', flexDirection: 'column', gap: '0.75rem' }}>
          {chatReports.length === 0 ? (
            <div className="empty-state">{dict.emptyNotifications}</div>
          ) : (
            chatReports.map((r) => (
              <div key={r.id} className="card" style={{ padding: '1rem', display: 'flex', justifyContent: 'space-between', alignItems: 'flex-start', gap: '0.75rem', flexWrap: 'wrap' }}>
                <div>
                  <strong>{r.reported_user_name}</strong>
                  <div style={{ fontSize: '0.85rem', color: 'var(--text-muted)' }}>
                    By {r.reporter_name} · Reason: <strong>{r.reason}</strong> · Status: <strong>{r.status}</strong>
                  </div>
                  {r.details ? <p style={{ margin: '0.35rem 0 0' }}>{r.details}</p> : null}
                </div>
                <div style={{ display: 'flex', gap: '0.4rem' }}>
                  <button type="button" className="btn btn-primary btn-sm" onClick={() => void updateChatReport(r.id, 'resolved')}>Resolve</button>
                  <button type="button" className="btn btn-secondary btn-sm" onClick={() => void updateChatReport(r.id, 'dismissed')}>Dismiss</button>
                </div>
              </div>
            ))
          )}
        </div>
      ) : null}

      {tab === 'users' ? (
        <div className="card" style={{ padding: '1rem', overflowX: 'auto' }}>
          <form
            style={{ display: 'flex', gap: '0.5rem', marginBottom: '0.75rem' }}
            onSubmit={(e) => {
              e.preventDefault();
              void loadTab('users');
            }}
          >
            <input className="input" style={{ maxWidth: 280 }} placeholder={dict.contactEmail} aria-label={dict.contactEmail} value={search} onChange={(e) => setSearch(e.target.value)} />
            <button type="submit" className="btn btn-secondary btn-sm">{dict.searchButton}</button>
          </form>
          <table style={{ width: '100%', borderCollapse: 'collapse', minWidth: 720 }}>
            <thead>
              <tr style={{ textAlign: 'left', borderBottom: '1px solid var(--border)' }}>
                <th style={{ padding: '0.6rem' }}>{dict.displayName}</th>
                <th style={{ padding: '0.6rem' }}>{dict.contactEmail}</th>
                <th style={{ padding: '0.6rem' }}>{dict.roleLabel}</th>
                <th style={{ padding: '0.6rem' }}>{dict.verifiedAgent}</th>
                <th style={{ padding: '0.6rem' }}>{dict.totalListings}</th>
                <th style={{ padding: '0.6rem' }} />
              </tr>
            </thead>
            <tbody>
              {users.map((u) => (
                <tr key={u.id} style={{ borderBottom: '1px solid var(--border)' }}>
                  <td style={{ padding: '0.6rem', fontWeight: 600 }}>{u.display_name}</td>
                  <td style={{ padding: '0.6rem' }}>{u.email}</td>
                  <td style={{ padding: '0.6rem' }}>
                    {isAdmin && user?.id !== u.id && !u.is_hrm ? (
                      <select
                        className="select"
                        style={{ width: 'auto' }}
                        aria-label={`${dict.roleLabel}: ${u.display_name}`}
                        value={u.role}
                        onChange={(e) => void changeRole(u, e.target.value as UserRole)}
                      >
                        {USER_ROLES.map((role) => (
                          <option key={role} value={role}>{roleLabel(role, dict)}</option>
                        ))}
                      </select>
                    ) : (
                      <span className="badge badge-type">{roleLabel(u.role, dict)}{u.is_hrm ? ' · BF-HRM' : ''}</span>
                    )}
                    {isAdmin && hrmConnected && !u.is_hrm && isStaff(u) ? (
                      <button type="button" className="btn btn-ghost btn-sm" onClick={() => void linkHrm(u)}>
                        {dict.linkHrm}
                      </button>
                    ) : null}
                  </td>
                  <td style={{ padding: '0.6rem' }}>
                    <button
                      type="button"
                      className={`btn btn-sm ${u.is_verified_agent ? 'btn-primary' : 'btn-secondary'}`}
                      disabled={!isAdmin}
                      onClick={() => void toggleVerifyAgent(u)}
                    >
                      <BadgeCheck size={14} /> {u.is_verified_agent ? dict.verifiedAgent : dict.verifyAgentBtn}
                    </button>
                  </td>
                  <td style={{ padding: '0.6rem' }}>{u.listing_count}</td>
                  <td style={{ padding: '0.6rem' }}>
                    {u.suspended_until && new Date(u.suspended_until) > new Date() ? (
                      <div>
                        <div style={{ fontSize: '0.8rem', color: '#dc2626' }} title={u.suspension_reason ?? undefined}>
                          {dict.suspendedUntil} {new Date(u.suspended_until).toLocaleDateString(locale === 'th' ? 'th-TH' : locale)}
                        </div>
                        <button type="button" className="btn btn-secondary btn-sm" onClick={() => void suspend(u, 0, '')}>
                          {dict.suspendLift}
                        </button>
                      </div>
                    ) : user?.id !== u.id && (isAdmin || (u.role !== 'admin' && u.role !== 'moderator')) ? (
                      <button type="button" className="btn btn-secondary btn-sm" onClick={() => setSuspending(u)}>
                        <Ban size={14} /> {dict.suspendUser}
                      </button>
                    ) : null}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      ) : null}

      {suspending ? (
        <div className="modal-backdrop">
          <form
            className="modal-card"
            style={{ display: 'flex', flexDirection: 'column', gap: '0.75rem' }}
            onSubmit={(e) => {
              e.preventDefault();
              void suspend(suspending, Number(suspendDays), suspendReason);
            }}
          >
            <h3 style={{ margin: 0 }}>{dict.suspendUser}: {suspending.display_name}</h3>
            <p style={{ margin: 0, color: 'var(--text-muted)' }}>{dict.suspendHint}</p>
            <label className="field">
              <span className="field-label">{dict.suspendDays}</span>
              <input className="input" type="number" required min={1} max={isAdmin ? 3650 : 30} value={suspendDays} onChange={(e) => setSuspendDays(e.target.value)} />
            </label>
            <label className="field">
              <span className="field-label">{dict.suspendReason}</span>
              <input className="input" required maxLength={500} value={suspendReason} onChange={(e) => setSuspendReason(e.target.value)} />
            </label>
            <div style={{ display: 'flex', justifyContent: 'flex-end', gap: '0.5rem' }}>
              <button type="button" className="btn btn-secondary btn-sm" onClick={() => setSuspending(null)}>{dict.cancel}</button>
              <button type="submit" className="btn btn-danger btn-sm">{dict.suspendUser}</button>
            </div>
          </form>
        </div>
      ) : null}

      {takingDown ? (
        <div className="modal-backdrop">
          <form className="modal-card" style={{ display: 'flex', flexDirection: 'column', gap: '0.75rem' }} onSubmit={takeDown}>
            <h3 style={{ margin: 0 }}>{dict.reviewTakeDown}: {takingDown.name}</h3>
            <textarea className="textarea" rows={3} required maxLength={1000} aria-label={dict.reviewNoteLabel} placeholder={dict.reviewRejectPlaceholder} value={takeDownNote} onChange={(e) => setTakeDownNote(e.target.value)} />
            <div style={{ display: 'flex', justifyContent: 'flex-end', gap: '0.5rem' }}>
              <button type="button" className="btn btn-secondary btn-sm" onClick={() => setTakingDown(null)}>{dict.cancel}</button>
              <button type="submit" className="btn btn-danger btn-sm">{dict.reviewTakeDown}</button>
            </div>
          </form>
        </div>
      ) : null}

      {tab === 'bankRates' ? (
        <div style={{ display: 'flex', flexDirection: 'column', gap: '1rem' }}>
          <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', flexWrap: 'wrap', gap: '0.5rem' }}>
            <h2 style={{ margin: 0, fontSize: '1.1rem', display: 'inline-flex', alignItems: 'center', gap: 6 }}>
              <Landmark size={18} color="var(--primary)" /> {dict.adminBankRates}
            </h2>
            <button type="button" className="btn btn-primary btn-sm" onClick={openNewBank}>
              <Plus size={14} /> {dict.adminBankAddBtn}
            </button>
          </div>

          <div className="card" style={{ padding: '1rem', overflowX: 'auto' }}>
            <table style={{ width: '100%', borderCollapse: 'collapse', minWidth: 780 }}>
              <thead>
                <tr style={{ textAlign: 'left', borderBottom: '1px solid var(--border)' }}>
                  <th style={{ padding: '0.6rem' }}>{dict.adminBankCode}</th>
                  <th style={{ padding: '0.6rem' }}>{dict.bankPromo3yLabel}</th>
                  <th style={{ padding: '0.6rem' }}>{dict.bankEffectiveLabel}</th>
                  <th style={{ padding: '0.6rem' }}>{dict.bankMrrLabel}</th>
                  <th style={{ padding: '0.6rem' }}>{dict.bankMaxLtvLabel} / {dict.bankMaxTermLabel}</th>
                  <th style={{ padding: '0.6rem' }}>{dict.adminBankActive}</th>
                  <th style={{ padding: '0.6rem' }} />
                </tr>
              </thead>
              <tbody>
                {bankRates.map((b) => (
                  <tr key={b.id} style={{ borderBottom: '1px solid var(--border)' }}>
                    <td style={{ padding: '0.6rem' }}>
                      <div style={{ display: 'flex', alignItems: 'center', gap: 8, fontWeight: 700 }}>
                        <span style={{ width: 12, height: 12, borderRadius: '50%', backgroundColor: b.brand_color, display: 'inline-block' }} />
                        <span>{b.code}</span>
                      </div>
                      <div style={{ fontSize: '0.78rem', color: 'var(--text-muted)' }}>
                        {b.name_th} · {b.name_en}
                      </div>
                    </td>
                    <td style={{ padding: '0.6rem', fontWeight: 700, color: 'var(--accent)' }}>{b.promo_rate_3y.toFixed(2)}%</td>
                    <td style={{ padding: '0.6rem' }}>{b.effective_rate.toFixed(2)}%</td>
                    <td style={{ padding: '0.6rem' }}>{b.mrr_rate.toFixed(3)}%</td>
                    <td style={{ padding: '0.6rem' }}>{b.max_ltv_percent}% / {b.max_term_years} {dict.bankYearsSuffix}</td>
                    <td style={{ padding: '0.6rem' }}>
                      <button
                        type="button"
                        className={`btn btn-sm ${b.is_active ? 'btn-primary' : 'btn-secondary'}`}
                        onClick={() => void toggleBankActive(b)}
                      >
                        {b.is_active ? dict.adminBankActive : dict.adminBankHidden}
                      </button>
                    </td>
                    <td style={{ padding: '0.6rem', display: 'flex', gap: '0.4rem' }}>
                      <button type="button" className="btn btn-secondary btn-sm" onClick={() => openEditBank(b)}>
                        <Pencil size={13} />
                      </button>
                      <button type="button" className="btn btn-danger btn-sm" onClick={() => void deleteBankRate(b.id)}>
                        <Trash2 size={13} />
                      </button>
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>

          {bankFormOpen ? (
            <div className="modal-backdrop" onClick={() => setBankFormOpen(false)}>
              <form
                className="modal-card"
                style={{ maxWidth: 620, display: 'flex', flexDirection: 'column', gap: '0.75rem' }}
                onClick={(e) => e.stopPropagation()}
                onSubmit={saveBankRate}
              >
                <h3 style={{ margin: 0 }}>{editingBankId ? dict.editListing : dict.adminBankAddBtn}</h3>
                <div style={{ display: 'grid', gridTemplateColumns: '1fr 1fr', gap: '0.65rem' }}>
                  <label className="field">
                    <span className="field-label">{dict.adminBankCode}</span>
                    <input className="input" required value={bankForm.code} onChange={(e) => setBankForm({ ...bankForm, code: e.target.value })} />
                  </label>
                  <label className="field">
                    <span className="field-label">{dict.adminBankColor}</span>
                    <input className="input" required pattern="^#[0-9A-Fa-f]{6}$" value={bankForm.brand_color} onChange={(e) => setBankForm({ ...bankForm, brand_color: e.target.value })} />
                  </label>
                  <label className="field">
                    <span className="field-label">{dict.adminBankNameTh}</span>
                    <input className="input" required value={bankForm.name_th} onChange={(e) => setBankForm({ ...bankForm, name_th: e.target.value })} />
                  </label>
                  <label className="field">
                    <span className="field-label">{dict.adminBankNameEn}</span>
                    <input className="input" required value={bankForm.name_en} onChange={(e) => setBankForm({ ...bankForm, name_en: e.target.value })} />
                  </label>
                  <label className="field">
                    <span className="field-label">{dict.bankPromo3yLabel} (%)</span>
                    <input className="input" type="number" step="0.01" min="0" max="25" required value={bankForm.promo_rate_3y} onChange={(e) => setBankForm({ ...bankForm, promo_rate_3y: e.target.value })} />
                  </label>
                  <label className="field">
                    <span className="field-label">{dict.bankEffectiveLabel} (%)</span>
                    <input className="input" type="number" step="0.01" min="0" max="25" required value={bankForm.effective_rate} onChange={(e) => setBankForm({ ...bankForm, effective_rate: e.target.value })} />
                  </label>
                  <label className="field">
                    <span className="field-label">{dict.bankMrrLabel} (%)</span>
                    <input className="input" type="number" step="0.005" min="0" max="25" required value={bankForm.mrr_rate} onChange={(e) => setBankForm({ ...bankForm, mrr_rate: e.target.value })} />
                  </label>
                  <label className="field">
                    <span className="field-label">{dict.bankMaxLtvLabel} (%)</span>
                    <input className="input" type="number" min="10" max="110" required value={bankForm.max_ltv_percent} onChange={(e) => setBankForm({ ...bankForm, max_ltv_percent: e.target.value })} />
                  </label>
                  <label className="field">
                    <span className="field-label">{dict.bankMaxTermLabel} ({dict.bankYearsSuffix})</span>
                    <input className="input" type="number" min="1" max="45" required value={bankForm.max_term_years} onChange={(e) => setBankForm({ ...bankForm, max_term_years: e.target.value })} />
                  </label>
                  <label className="field">
                    <span className="field-label">{dict.adminBankOrder}</span>
                    <input className="input" type="number" min="0" max="999" required value={bankForm.sort_order} onChange={(e) => setBankForm({ ...bankForm, sort_order: e.target.value })} />
                  </label>
                </div>
                <label className="field">
                  <span className="field-label">{dict.adminBankNoteTh}</span>
                  <input className="input" value={bankForm.note_th} onChange={(e) => setBankForm({ ...bankForm, note_th: e.target.value })} />
                </label>
                <label className="field">
                  <span className="field-label">{dict.adminBankNoteEn}</span>
                  <input className="input" value={bankForm.note_en} onChange={(e) => setBankForm({ ...bankForm, note_en: e.target.value })} />
                </label>
                <label style={{ display: 'flex', alignItems: 'center', gap: '0.5rem' }}>
                  <input type="checkbox" checked={bankForm.is_active} onChange={(e) => setBankForm({ ...bankForm, is_active: e.target.checked })} />
                  <span>{dict.adminBankActive}</span>
                </label>
                <div style={{ display: 'flex', justifyContent: 'flex-end', gap: '0.5rem' }}>
                  <button type="button" className="btn btn-secondary btn-sm" onClick={() => setBankFormOpen(false)}>
                    {dict.cancel}
                  </button>
                  <button type="submit" className="btn btn-primary btn-sm">
                    {dict.saveChanges}
                  </button>
                </div>
              </form>
            </div>
          ) : null}
        </div>
      ) : null}

      {tab === 'settings' ? (
        <form className="card" style={{ padding: '1.5rem', maxWidth: 560, display: 'flex', flexDirection: 'column', gap: '1rem' }} onSubmit={saveSettings}>
          <label style={{ display: 'flex', alignItems: 'center', gap: '0.5rem', cursor: 'pointer' }}>
            <input type="checkbox" checked={maintenance} onChange={(e) => setMaintenance(e.target.checked)} />
            <strong>{dict.maintenanceMode}</strong>
          </label>
          <label style={{ display: 'flex', alignItems: 'center', gap: '0.5rem', cursor: 'pointer' }}>
            <input type="checkbox" checked={annActive} onChange={(e) => setAnnActive(e.target.checked)} />
            <strong>{dict.announcementBanner}</strong>
          </label>
          <label className="field">
            <span className="field-label">{dict.announcementText}</span>
            <input className="input" value={annText} onChange={(e) => setAnnText(e.target.value)} />
          </label>
          <button type="submit" className="btn btn-primary" style={{ alignSelf: 'flex-start' }}>
            {dict.saveChanges}
          </button>
        </form>
      ) : null}
    </div>
  );
}
