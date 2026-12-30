'use client';

import React, { useState } from 'react';
import Link from 'next/link';
import { Bookmark, ExternalLink, Trash2 } from 'lucide-react';
import type { SavedSearch } from '@/lib/types';
import { useApp } from './AppShell';
import { apiProxy } from '@/lib/api-client';

export function SavedSearchesClient({ initialItems }: { initialItems: SavedSearch[] }) {
  const { dict, toast } = useApp();
  const [items, setItems] = useState(initialItems);

  const remove = async (id: string) => {
    try {
      await apiProxy(`saved-searches/${id}`, { method: 'DELETE' });
      setItems((prev) => prev.filter((s) => s.id !== id));
    } catch {
      toast(dict.contactError, 'error');
    }
  };

  const toQueryString = (filters: SavedSearch['filters']) => {
    const params = new URLSearchParams();
    Object.entries(filters ?? {}).forEach(([k, v]) => {
      if (v !== undefined && v !== null && String(v).trim() !== '') {
        params.set(k, String(v));
      }
    });
    return params.toString();
  };

  if (items.length === 0) {
    return (
      <div className="empty-state">
        <p>{dict.emptySavedSearches}</p>
        <Link href="/properties" className="btn btn-primary btn-sm" style={{ marginTop: '0.75rem' }}>
          {dict.navProperties}
        </Link>
      </div>
    );
  }

  return (
    <div style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fill, minmax(290px, 1fr))', gap: '1rem' }}>
      {items.map((s) => {
        const qs = toQueryString(s.filters);
        const chips = Object.entries(s.filters ?? {}).filter(([, v]) => Boolean(v));
        return (
          <div key={s.id} className="card" style={{ padding: '1.1rem', display: 'flex', flexDirection: 'column', gap: '0.75rem' }}>
            <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', gap: '0.5rem' }}>
              <strong style={{ display: 'inline-flex', alignItems: 'center', gap: 6 }}>
                <Bookmark size={16} color="var(--primary)" /> {s.name}
              </strong>
              <button type="button" className="btn btn-ghost btn-sm" onClick={() => void remove(s.id)} aria-label="Delete">
                <Trash2 size={15} />
              </button>
            </div>
            <div style={{ display: 'flex', gap: '0.35rem', flexWrap: 'wrap' }}>
              {chips.map(([k, v]) => (
                <span key={k} className="chip" style={{ fontSize: '0.78rem' }}>
                  {k}: {String(v)}
                </span>
              ))}
            </div>
            <Link href={`/properties${qs ? `?${qs}` : ''}`} className="btn btn-primary btn-sm" style={{ alignSelf: 'flex-start' }}>
              <ExternalLink size={14} /> {dict.runSearch}
            </Link>
          </div>
        );
      })}
    </div>
  );
}
