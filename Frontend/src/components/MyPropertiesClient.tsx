'use client';

import React, { useMemo, useState } from 'react';
import Link from 'next/link';
import { MessageSquare, Pencil, Plus, Trash2 } from 'lucide-react';
import type { ApiResponse, ContactInquiry, Property } from '@/lib/types';
import { useApp } from './AppShell';
import { PropertyCard } from './PropertyCard';
import { apiProxy } from '@/lib/api-client';

export function MyPropertiesClient({ initialItems }: { initialItems: Property[] }) {
  const { dict, toast } = useApp();
  const [items, setItems] = useState(initialItems);
  const [query, setQuery] = useState('');
  const [statusFilter, setStatusFilter] = useState('');
  const [deleteTarget, setDeleteTarget] = useState<Property | null>(null);
  const [inquiriesTarget, setInquiriesTarget] = useState<Property | null>(null);
  const [inquiries, setInquiries] = useState<ContactInquiry[]>([]);
  const [loadingInq, setLoadingInq] = useState(false);

  const filtered = useMemo(() => {
    return items.filter((p) => {
      if (statusFilter && String(p.status) !== statusFilter) return false;
      if (query.trim() && !p.name.toLowerCase().includes(query.trim().toLowerCase())) return false;
      return true;
    });
  }, [items, query, statusFilter]);

  const handleStatusChange = async (id: string, status: number) => {
    try {
      const res = await apiProxy<ApiResponse<Property>>(`properties/${id}/status`, {
        method: 'PATCH',
        body: JSON.stringify({ status }),
      });
      setItems((prev) => prev.map((p) => (p.id === id ? res.data : p)));
      toast(dict.updateStatus, 'success');
    } catch {
      toast(dict.contactError, 'error');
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
                  <Link href={`/listings/${prop.id}/edit`} className="btn btn-secondary btn-sm">
                    <Pencil size={13} /> {dict.editListing}
                  </Link>
                  <button type="button" className="btn btn-secondary btn-sm" onClick={() => openInquiries(prop)}>
                    <MessageSquare size={13} /> {dict.viewInquiries}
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
                    {inq.message ? <p style={{ margin: '0.4rem 0 0', fontSize: '0.9rem' }}>{inq.message}</p> : null}
                  </div>
                ))}
              </div>
            )}
            <div style={{ display: 'flex', justifyContent: 'flex-end', marginTop: '1rem' }}>
              <button type="button" className="btn btn-secondary btn-sm" onClick={() => setInquiriesTarget(null)}>
                {dict.cancel}
              </button>
            </div>
          </div>
        </div>
      ) : null}
    </div>
  );
}
