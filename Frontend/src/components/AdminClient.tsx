'use client';

import React, { useEffect, useState } from 'react';
import Link from 'next/link';
import { BadgeCheck, Sparkles, Trash2 } from 'lucide-react';
import type {
  AdminOverview,
  AdminPropertyItem,
  AdminReportItem,
  AdminUserItem,
  ApiResponse,
  ChatReportItem,
  PaginatedResponse,
  SystemStatus,
} from '@/lib/types';
import { useApp } from './AppShell';
import { apiProxy } from '@/lib/api-client';

type TabKey = 'overview' | 'properties' | 'reports' | 'chatReports' | 'users' | 'settings';

export function AdminClient({
  initialOverview,
  initialStatus,
}: {
  initialOverview: AdminOverview;
  initialStatus: SystemStatus;
}) {
  const { user, dict, toast } = useApp();
  const [tab, setTab] = useState<TabKey>('overview');
  const [overview, setOverview] = useState(initialOverview);
  const [properties, setProperties] = useState<AdminPropertyItem[]>([]);
  const [reports, setReports] = useState<AdminReportItem[]>([]);
  const [chatReports, setChatReports] = useState<ChatReportItem[]>([]);
  const [users, setUsers] = useState<AdminUserItem[]>([]);
  const [maintenance, setMaintenance] = useState(initialStatus.maintenance);
  const [annActive, setAnnActive] = useState(initialStatus.announcement.active);
  const [annText, setAnnText] = useState(initialStatus.announcement.text ?? '');
  const [search, setSearch] = useState('');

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
      }
    } catch {
      toast(dict.contactError, 'error');
    }
  };

  useEffect(() => {
    if (tab !== 'settings') void loadTab(tab);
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

  const toggleRole = async (u: AdminUserItem) => {
    const nextRole = u.role === 'admin' ? 'user' : 'admin';
    try {
      const res = await apiProxy<ApiResponse<AdminUserItem>>(`admin/users/${u.id}/role`, {
        method: 'PATCH',
        body: JSON.stringify({ role: nextRole }),
      });
      setUsers((prev) => prev.map((row) => (row.id === u.id ? res.data : row)));
      toast(dict.saveChanges, 'success');
    } catch {
      toast(dict.contactError, 'error');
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

  const tabs: Array<{ key: TabKey; label: string }> = [
    { key: 'overview', label: dict.adminOverview },
    { key: 'properties', label: dict.adminProperties },
    { key: 'reports', label: `${dict.adminReports} (${overview.open_reports})` },
    { key: 'chatReports', label: dict.adminChatReports },
    { key: 'users', label: dict.adminUsers },
    { key: 'settings', label: dict.adminSettings },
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
                  </td>
                  <td style={{ padding: '0.6rem' }}>{p.listing_intent}</td>
                  <td style={{ padding: '0.6rem' }}>{p.province}</td>
                  <td style={{ padding: '0.6rem' }}>
                    <button type="button" className={`btn btn-sm ${p.is_verified ? 'btn-primary' : 'btn-secondary'}`} onClick={() => void toggleVerify(p)}>
                      <BadgeCheck size={14} /> {p.is_verified ? dict.verifiedBadge : dict.toggleVerified}
                    </button>
                  </td>
                  <td style={{ padding: '0.6rem' }}>
                    <button type="button" className={`btn btn-sm ${p.is_featured ? 'btn-accent' : 'btn-secondary'}`} onClick={() => void toggleFeature(p)}>
                      <Sparkles size={14} /> {p.is_featured ? dict.featuredBadge : dict.toggleFeatured}
                    </button>
                  </td>
                  <td style={{ padding: '0.6rem' }}>{p.open_reports}</td>
                  <td style={{ padding: '0.6rem' }}>
                    <button type="button" className="btn btn-danger btn-sm" onClick={() => void deleteProp(p.id)}>
                      <Trash2 size={14} />
                    </button>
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
          <table style={{ width: '100%', borderCollapse: 'collapse', minWidth: 720 }}>
            <thead>
              <tr style={{ textAlign: 'left', borderBottom: '1px solid var(--border)' }}>
                <th style={{ padding: '0.6rem' }}>{dict.displayName}</th>
                <th style={{ padding: '0.6rem' }}>{dict.contactEmail}</th>
                <th style={{ padding: '0.6rem' }}>Role</th>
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
                  <td style={{ padding: '0.6rem' }}><span className="badge badge-type">{u.role}</span></td>
                  <td style={{ padding: '0.6rem' }}>
                    <button
                      type="button"
                      className={`btn btn-sm ${u.is_verified_agent ? 'btn-primary' : 'btn-secondary'}`}
                      onClick={() => void toggleVerifyAgent(u)}
                    >
                      <BadgeCheck size={14} /> {u.is_verified_agent ? dict.verifiedAgent : dict.verifyAgentBtn}
                    </button>
                  </td>
                  <td style={{ padding: '0.6rem' }}>{u.listing_count}</td>
                  <td style={{ padding: '0.6rem' }}>
                    {user?.id !== u.id ? (
                      <button type="button" className="btn btn-secondary btn-sm" onClick={() => void toggleRole(u)}>
                        {u.role === 'admin' ? dict.demoteUser : dict.promoteAdmin}
                      </button>
                    ) : null}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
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
