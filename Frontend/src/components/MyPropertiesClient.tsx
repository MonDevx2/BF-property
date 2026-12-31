'use client';

import React, { useMemo, useState } from 'react';
import Link from 'next/link';
import { BarChart3, Eye, Heart, Home, KeyRound, MessageSquare, Pencil, Plus, Share2, Sparkles, Trash2 } from 'lucide-react';
import type { ApiResponse, ContactInquiry, OwnerAnalytics, Property, SocialShareChannel } from '@/lib/types';
import { useApp } from './AppShell';
import { BoostPaymentModal } from './BoostPaymentModal';
import { PropertyCard } from './PropertyCard';
import { SocialShareModal } from './SocialShareModal';
import { formatPrice } from '@/lib/currency';
import { buildPropertyShareCaption } from '@/lib/social-share';
import { apiProxy } from '@/lib/api-client';
import { fill, formatBaht, formatMoment } from '@/lib/hotel';
import { isProfessional } from '@/lib/roles';

export function MyPropertiesClient({
  initialItems,
  analytics,
}: {
  initialItems: Property[];
  analytics: OwnerAnalytics | null;
}) {
  const { user, dict, toast, locale, currency, exchangeRates, boostPrice } = useApp();
  const [items, setItems] = useState(initialItems);
  const [query, setQuery] = useState('');
  const [statusFilter, setStatusFilter] = useState('');
  const [deleteTarget, setDeleteTarget] = useState<Property | null>(null);
  const [inquiriesTarget, setInquiriesTarget] = useState<Property | null>(null);
  const [shareTarget, setShareTarget] = useState<Property | null>(null);
  const [boostTarget, setBoostTarget] = useState<Property | null>(null);
  const [inquiries, setInquiries] = useState<ContactInquiry[]>([]);
  const [loadingInq, setLoadingInq] = useState(false);

  const filtered = useMemo(() => {
    return items.filter((p) => {
      if (statusFilter && String(p.status) !== statusFilter) return false;
      if (query.trim() && !p.name.toLowerCase().includes(query.trim().toLowerCase())) return false;
      return true;
    });
  }, [items, query, statusFilter]);

  const maxViews = useMemo(() => {
    if (!analytics?.properties.length) return 1;
    return Math.max(1, ...analytics.properties.map((p) => p.view_count));
  }, [analytics]);

  const handleStatusChange = async (id: string, status: number) => {
    try {
      const res = await apiProxy<ApiResponse<Property>>(`properties/${id}/status`, {
        method: 'PATCH',
        body: JSON.stringify({ status }),
      });
      setItems((prev) => prev.map((p) => (p.id === id ? res.data : p)));
      toast(dict.updateStatus, 'success');
    } catch (err) {
      const full = err instanceof Error && /open listings/.test(err.message);
      toast(full ? dict.listingLimitReached : dict.contactError, 'error');
    }
  };

  const confirmAvailable = async (id: string) => {
    try {
      const res = await apiProxy<ApiResponse<Property>>(`properties/${id}/still-available`, { method: 'POST' });
      setItems((prev) => prev.map((p) => (p.id === id ? res.data : p)));
      toast(dict.stillAvailableThanks, 'success');
    } catch {
      toast(dict.contactError, 'error');
    }
  };

  const handleBoostToggle = async (prop: Property) => {
    try {
      const res = await apiProxy<ApiResponse<Property>>(`properties/${prop.id}/boost`, {
        method: 'POST',
        body: JSON.stringify({ is_featured: !prop.is_featured, days: 7 }),
      });
      setItems((prev) => prev.map((p) => (p.id === prop.id ? res.data : p)));
      toast(res.data.is_featured ? dict.boostedActive : dict.saveChanges, 'success');
    } catch (err) {
      toast(err instanceof Error ? err.message : dict.boostLimitHint, 'error');
    }
  };

  const confirmDelete = async () => {
    if (!deleteTarget) return;
    try {
      await apiProxy(`properties/${deleteTarget.id}`, { method: 'DELETE' });
      setItems((prev) => prev.filter((p) => p.id !== deleteTarget.id));
      toast(dict.deleteListing, 'success');
    } catch {
      toast(dict.contactError, 'error');
    } finally {
      setDeleteTarget(null);
    }
  };

  const openInquiries = async (prop: Property) => {
    setInquiriesTarget(prop);
    setLoadingInq(true);
    setInquiries([]);
    try {
      const res = await apiProxy<ApiResponse<ContactInquiry[]>>(`properties/${prop.id}/inquiries`);
      setInquiries(res.data);
    } catch {
      toast(dict.contactError, 'error');
    } finally {
      setLoadingInq(false);
    }
  };

  return (
    <div>
      {analytics ? (
        <section className="card" style={{ padding: '1.25rem', marginBottom: '1.5rem' }}>
          <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', marginBottom: '1rem', flexWrap: 'wrap', gap: '0.5rem' }}>
            <h2 style={{ margin: 0, fontSize: '1.1rem', display: 'inline-flex', alignItems: 'center', gap: 6 }}>
              <BarChart3 size={18} color="var(--primary)" /> {dict.analyticsTitle}
            </h2>
            <Link href="/inquiries" className="btn btn-secondary btn-sm">
              <MessageSquare size={14} /> {dict.inquiriesTitle}
            </Link>
          </div>
          <div style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fit, minmax(150px, 1fr))', gap: '0.75rem', marginBottom: analytics.properties.length ? '1rem' : 0 }}>
            <div className="card" style={{ padding: '0.85rem', background: 'var(--surface-alt)' }}>
              <div style={{ fontSize: '0.78rem', color: 'var(--text-muted)', display: 'flex', alignItems: 'center', gap: 4 }}>
                <Home size={13} /> {dict.totalListings}
              </div>
              <div style={{ fontSize: '1.5rem', fontWeight: 700 }}>{analytics.total_listings}</div>
            </div>
            <div className="card" style={{ padding: '0.85rem', background: 'var(--surface-alt)' }}>
              <div style={{ fontSize: '0.78rem', color: 'var(--text-muted)', display: 'flex', alignItems: 'center', gap: 4 }}>
                <Eye size={13} /> {dict.totalViews}
              </div>
              <div style={{ fontSize: '1.5rem', fontWeight: 700 }}>{analytics.total_views.toLocaleString()}</div>
            </div>
            <div className="card" style={{ padding: '0.85rem', background: 'var(--surface-alt)' }}>
              <div style={{ fontSize: '0.78rem', color: 'var(--text-muted)', display: 'flex', alignItems: 'center', gap: 4 }}>
                <Share2 size={13} /> {dict.sharesCountLabel}
              </div>
              <div style={{ fontSize: '1.5rem', fontWeight: 700 }}>{(analytics.total_shares ?? 0).toLocaleString()}</div>
            </div>
            <div className="card" style={{ padding: '0.85rem', background: 'var(--surface-alt)' }}>
              <div style={{ fontSize: '0.78rem', color: 'var(--text-muted)', display: 'flex', alignItems: 'center', gap: 4 }}>
                <Heart size={13} /> {dict.totalFavorites}
              </div>
              <div style={{ fontSize: '1.5rem', fontWeight: 700 }}>{analytics.total_favorites}</div>
            </div>
            <div className="card" style={{ padding: '0.85rem', background: 'var(--surface-alt)' }}>
              <div style={{ fontSize: '0.78rem', color: 'var(--text-muted)', display: 'flex', alignItems: 'center', gap: 4 }}>
                <MessageSquare size={13} /> {dict.totalInquiries}
              </div>
              <div style={{ fontSize: '1.5rem', fontWeight: 700 }}>
                {analytics.total_inquiries}
                {analytics.pending_appointments > 0 ? (
                  <span style={{ fontSize: '0.78rem', color: '#d97706', marginLeft: 6 }}>
                    ({analytics.pending_appointments} {dict.pendingViewings})
                  </span>
                ) : null}
              </div>
            </div>
          </div>

          {analytics.properties.length > 0 ? (
            <div style={{ display: 'flex', flexDirection: 'column', gap: '0.5rem' }}>
              {analytics.properties.slice(0, 6).map((p) => {
                const pct = Math.max(4, Math.round((p.view_count / maxViews) * 100));
                return (
                  <div key={p.id} style={{ display: 'grid', gridTemplateColumns: 'minmax(140px, 240px) 1fr auto', alignItems: 'center', gap: '0.75rem', fontSize: '0.84rem' }}>
                    <Link href={`/properties/${p.slug}`} style={{ overflow: 'hidden', textOverflow: 'ellipsis', whiteSpace: 'nowrap', fontWeight: 600 }}>
                      {p.name}
                    </Link>
                    <div style={{ height: 10, borderRadius: 999, background: 'var(--surface-alt)', overflow: 'hidden' }}>
                      <div style={{ width: `${pct}%`, height: '100%', background: 'var(--primary)', borderRadius: 999 }} />
                    </div>
                    <span style={{ color: 'var(--text-muted)', whiteSpace: 'nowrap' }}>
                      {p.view_count} {dict.views} · {p.share_count ?? 0} ↗ · {p.favorite_count} ♥ · {p.inquiry_count} ✉
                    </span>
                  </div>
                );
              })}
            </div>
          ) : null}
        </section>
      ) : null}

      <div style={{ display: 'flex', gap: '0.75rem', flexWrap: 'wrap', marginBottom: '1.25rem' }}>
        <input
          className="input"
          style={{ maxWidth: 320 }}
          placeholder={dict.searchKeywordPlaceholder}
          value={query}
          onChange={(e) => setQuery(e.target.value)}
        />
        <select
          className="select"
          style={{ maxWidth: 200 }}
          value={statusFilter}
          onChange={(e) => setStatusFilter(e.target.value)}
        >
          <option value="">{dict.allStatuses}</option>
          <option value="1">{dict.statusReady}</option>
          <option value="2">{dict.statusNegotiating}</option>
          <option value="3">{dict.statusSold}</option>
          <option value="4">{dict.statusPrivate}</option>
        </select>
        <Link href="/listings/new" className="btn btn-primary" style={{ marginLeft: 'auto' }}>
          <Plus size={16} /> {dict.navAddListing}
        </Link>
      </div>

      {filtered.length === 0 ? (
        <div className="empty-state">
          <p>{dict.emptyMyProperties}</p>
          <Link href="/listings/new" className="btn btn-primary btn-sm" style={{ marginTop: '0.75rem' }}>
            {dict.navAddListing}
          </Link>
        </div>
      ) : (
        <div className="property-grid">
          {filtered.map((prop) => (
            <PropertyCard
              key={prop.id}
              property={prop}
              footerActions={
                <>
                  {prop.review_status === 'rejected' ? (
                    <div className="alert alert-error" style={{ width: '100%', margin: 0 }}>
                      <strong>{dict.reviewNoteLabel}:</strong> {prop.review_note}
                    </div>
                  ) : null}
                  {prop.asked_at ? (
                    <div className="alert alert-info" style={{ width: '100%', margin: 0 }}>
                      <div style={{ marginBottom: '0.5rem' }}>
                        {prop.status === 4 ? dict.stillAvailableHidden : dict.stillAvailableAsk}
                      </div>
                      <div style={{ display: 'flex', gap: '0.4rem', flexWrap: 'wrap' }}>
                        <button type="button" className="btn btn-primary btn-sm" onClick={() => void confirmAvailable(prop.id)}>
                          {dict.stillAvailableYes}
                        </button>
                        <button type="button" className="btn btn-secondary btn-sm" onClick={() => void handleStatusChange(prop.id, 3)}>
                          {dict.stillAvailableNo}
                        </button>
                      </div>
                    </div>
                  ) : null}
                  <select
                    aria-label={dict.updateStatus}
                    className="select"
                    style={{ width: 'auto', padding: '0.32rem 0.5rem', fontSize: '0.8rem' }}
                    value={prop.status}
                    onChange={(e) => handleStatusChange(prop.id, Number(e.target.value))}
                  >
                    <option value={1}>{dict.statusReady}</option>
                    <option value={2}>{dict.statusNegotiating}</option>
                    <option value={3}>{dict.statusSold}</option>
                    <option value={4}>{dict.statusPrivate}</option>
                  </select>
                  {boostPrice && prop.is_featured && prop.featured_until ? (
                    <span className="badge badge-type">
                      {fill(dict.boostUntil, { date: formatMoment(prop.featured_until, locale) })}
                    </span>
                  ) : null}
                  {boostPrice && prop.review_status === 'approved' && prop.status < 3 ? (
                    <button type="button" className="btn btn-accent btn-sm" onClick={() => setBoostTarget(prop)}>
                      <Sparkles size={13} /> {fill(dict.boostBuy, { price: formatBaht(boostPrice, locale) })}
                    </button>
                  ) : null}
                  {!boostPrice && isProfessional(user) && prop.review_status === 'approved' ? (
                    <button
                      type="button"
                      className={`btn btn-sm ${prop.is_featured ? 'btn-accent' : 'btn-secondary'}`}
                      onClick={() => void handleBoostToggle(prop)}
                      title={dict.boostLimitHint}
                    >
                      <Sparkles size={13} /> {prop.is_featured ? dict.boostedActive : dict.boostListing}
                    </button>
                  ) : null}
                  {prop.listing_intent === 'rent' ? (
                    <Link href={`/rentals/new?property=${prop.id}`} className="btn btn-secondary btn-sm">
                      <KeyRound size={13} /> {dict.rentalCare}
                    </Link>
                  ) : null}
                  <Link href={`/listings/${prop.id}/edit`} className="btn btn-secondary btn-sm">
                    <Pencil size={13} /> {prop.review_status === 'rejected' ? dict.reviewFixAndResend : dict.editListing}
                  </Link>
                  <button type="button" className="btn btn-secondary btn-sm" onClick={() => openInquiries(prop)}>
                    <MessageSquare size={13} /> {dict.viewInquiries}
                  </button>
                  <button type="button" className="btn btn-secondary btn-sm" onClick={() => setShareTarget(prop)}>
                    <Share2 size={13} /> {dict.share}
                  </button>
                  <button type="button" className="btn btn-danger btn-sm" onClick={() => setDeleteTarget(prop)}>
                    <Trash2 size={13} />
                  </button>
                </>
              }
            />
          ))}
        </div>
      )}

      {boostTarget ? <BoostPaymentModal property={boostTarget} onClose={() => setBoostTarget(null)} /> : null}

      {deleteTarget ? (
        <div className="modal-backdrop">
          <div className="modal-card">
            <h3 style={{ marginTop: 0 }}>{dict.deleteListing}</h3>
            <p>{dict.confirmDelete}</p>
            <p><strong>{deleteTarget.name}</strong></p>
            <div style={{ display: 'flex', justifyContent: 'flex-end', gap: '0.5rem' }}>
              <button type="button" className="btn btn-secondary btn-sm" onClick={() => setDeleteTarget(null)}>
                {dict.cancel}
              </button>
              <button type="button" className="btn btn-danger btn-sm" onClick={confirmDelete}>
                {dict.confirm}
              </button>
            </div>
          </div>
        </div>
      ) : null}

      {inquiriesTarget ? (
        <div className="modal-backdrop">
          <div className="modal-card">
            <h3 style={{ marginTop: 0 }}>{dict.viewInquiries}: {inquiriesTarget.name}</h3>
            {loadingInq ? (
              <p>{dict.loading}</p>
            ) : inquiries.length === 0 ? (
              <p style={{ color: 'var(--text-muted)' }}>{dict.noInquiries}</p>
            ) : (
              <div style={{ display: 'flex', flexDirection: 'column', gap: '0.75rem' }}>
                {inquiries.map((inq) => (
                  <div key={inq.id} className="card" style={{ padding: '0.85rem', background: 'var(--surface-alt)' }}>
                    <strong>{inq.name}</strong>
                    <div style={{ fontSize: '0.84rem', color: 'var(--text-muted)' }}>
                      {inq.email} · {inq.phone}
                    </div>
                    {inq.preferred_date ? (
                      <div style={{ fontSize: '0.8rem', color: 'var(--primary)', marginTop: 2 }}>
                        {dict.viewingDate}: {inq.preferred_date} {inq.preferred_time || ''} ({inq.appointment_status || 'pending'})
                      </div>
                    ) : null}
                    {inq.message ? <p style={{ margin: '0.4rem 0 0', fontSize: '0.9rem' }}>{inq.message}</p> : null}
                  </div>
                ))}
              </div>
            )}
            <div style={{ display: 'flex', justifyContent: 'space-between', marginTop: '1rem' }}>
              <Link href="/inquiries" className="btn btn-primary btn-sm">
                {dict.inquiriesTitle}
              </Link>
              <button type="button" className="btn btn-secondary btn-sm" onClick={() => setInquiriesTarget(null)}>
                {dict.cancel}
              </button>
            </div>
          </div>
        </div>
      ) : null}

      {shareTarget ? (
        <SocialShareModal
          open={Boolean(shareTarget)}
          onClose={() => setShareTarget(null)}
          title={dict.shareSocialTitle}
          shareTitle={shareTarget.name}
          shareUrl={
            typeof window !== 'undefined'
              ? `${window.location.origin}/properties/${encodeURIComponent(shareTarget.slug)}`
              : `/properties/${encodeURIComponent(shareTarget.slug)}`
          }
          ogImageUrl={`/properties/${encodeURIComponent(shareTarget.slug)}/opengraph-image`}
          downloadFilename={`bf-property-${shareTarget.slug}.png`}
          {...buildPropertyShareCaption(shareTarget, {
            formattedPrice: formatPrice(shareTarget.price, currency, locale, exchangeRates.rates),
            url:
              typeof window !== 'undefined'
                ? `${window.location.origin}/properties/${encodeURIComponent(shareTarget.slug)}`
                : `https://bf-property.local/properties/${encodeURIComponent(shareTarget.slug)}`,
            locale,
          })}
          onChannelAction={(channel: SocialShareChannel) => {
            void apiProxy(`properties/${shareTarget.id}/share`, {
              method: 'POST',
              body: JSON.stringify({ channel }),
            }).catch(() => undefined);
          }}
        />
      ) : null}
    </div>
  );
}
