'use client';

import React, { useEffect, useState } from 'react';
import Link from 'next/link';
import { Clock, Trash2 } from 'lucide-react';
import type { Property } from '@/lib/types';
import { useApp } from './AppShell';
import { formatPrice } from '@/lib/currency';
import { getRentSuffix, resolveImageUrl } from '@/lib/property-helpers';

const RECENTLY_VIEWED_KEY = 'bf_recently_viewed';
const MAX_RECENT = 8;

export interface RecentlyViewedItem {
  id: string;
  slug: string;
  name: string;
  province: string;
  district: string;
  price: number;
  listing_intent: 'sale' | 'rent';
  image: string;
  viewedAt: number;
}

export function recordRecentlyViewed(property: Property) {
  if (typeof window === 'undefined') return;
  try {
    const raw = window.localStorage.getItem(RECENTLY_VIEWED_KEY);
    const prev: RecentlyViewedItem[] = raw ? (JSON.parse(raw) as RecentlyViewedItem[]) : [];
    const safeList = Array.isArray(prev) ? prev.filter((item) => item && item.id !== property.id) : [];
    const img = resolveImageUrl(
      property.first_image || property.outside_images?.[0]?.thumbnail || property.outside_images?.[0]?.original
    );
    const entry: RecentlyViewedItem = {
      id: property.id,
      slug: property.slug,
      name: property.name,
      province: property.province,
      district: property.district,
      price: property.price,
      listing_intent: property.listing_intent === 'rent' ? 'rent' : 'sale',
      image: img,
      viewedAt: Date.now(),
    };
    window.localStorage.setItem(RECENTLY_VIEWED_KEY, JSON.stringify([entry, ...safeList].slice(0, MAX_RECENT)));
  } catch {
    // ignore storage errors
  }
}

export function RecentlyViewedShelf({
  excludeId,
  compact = false,
}: {
  excludeId?: string;
  compact?: boolean;
}) {
  const { dict, currency, locale, exchangeRates } = useApp();
  const [items, setItems] = useState<RecentlyViewedItem[]>([]);

  useEffect(() => {
    try {
      const raw = window.localStorage.getItem(RECENTLY_VIEWED_KEY);
      if (!raw) return;
      const parsed = JSON.parse(raw) as RecentlyViewedItem[];
      if (!Array.isArray(parsed)) return;
      setItems(parsed.filter((i) => i && i.slug && i.id !== excludeId).slice(0, MAX_RECENT));
    } catch {
      setItems([]);
    }
  }, [excludeId]);

  const clearAll = () => {
    try {
      window.localStorage.removeItem(RECENTLY_VIEWED_KEY);
    } catch {
      // ignore
    }
    setItems([]);
  };

  if (items.length === 0) return null;

  return (
    <section className={compact ? '' : 'section'} aria-label={dict.recentlyViewedTitle}>
      <div className={compact ? '' : 'container'}>
        <div
          style={{
            display: 'flex',
            alignItems: 'center',
            justifyContent: 'space-between',
            gap: '0.75rem',
            marginBottom: '0.85rem',
            flexWrap: 'wrap',
          }}
        >
          <div style={{ display: 'inline-flex', alignItems: 'center', gap: '0.45rem' }}>
            <Clock size={18} color="var(--primary)" />
            <h2 style={{ margin: 0, fontSize: compact ? '1.15rem' : '1.4rem' }}>{dict.recentlyViewedTitle}</h2>
          </div>
          <button type="button" className="btn btn-ghost btn-sm" onClick={clearAll}>
            <Trash2 size={14} /> {dict.recentlyViewedClear}
          </button>
        </div>

        <div
          style={{
            display: 'grid',
            gridTemplateColumns: 'repeat(auto-fill, minmax(215px, 1fr))',
            gap: '0.85rem',
          }}
        >
          {items.map((item) => {
            const safeImg = resolveImageUrl(item.image);
            const suffix = item.listing_intent === 'rent' ? getRentSuffix(locale) : '';
            return (
              <Link
                key={item.id}
                href={`/properties/${encodeURIComponent(item.slug)}`}
                className="card"
                style={{
                  textDecoration: 'none',
                  overflow: 'hidden',
                  display: 'flex',
                  flexDirection: 'column',
                }}
              >
                <img
                  src={safeImg}
                  alt={item.name}
                  style={{ width: '100%', height: 120, objectFit: 'cover' }}
                />
                <div style={{ padding: '0.65rem 0.75rem', display: 'flex', flexDirection: 'column', gap: '0.2rem' }}>
                  <strong
                    style={{
                      fontSize: '0.9rem',
                      color: 'var(--text)',
                      whiteSpace: 'nowrap',
                      overflow: 'hidden',
                      textOverflow: 'ellipsis',
                    }}
                  >
                    {item.name}
                  </strong>
                  <span style={{ fontSize: '0.78rem', color: 'var(--text-muted)' }}>
                    {[item.district, item.province].filter(Boolean).join(', ')}
                  </span>
                  <span style={{ fontSize: '0.9rem', fontWeight: 700, color: 'var(--primary)' }}>
                    {formatPrice(item.price, currency, locale, exchangeRates.rates)}
                    {suffix}
                  </span>
                </div>
              </Link>
            );
          })}
        </div>
      </div>
    </section>
  );
}
