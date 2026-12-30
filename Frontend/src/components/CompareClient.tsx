'use client';

import React, { useEffect, useState } from 'react';
import Link from 'next/link';
import { BadgeCheck, Trash2 } from 'lucide-react';
import type { ApiResponse, Property } from '@/lib/types';
import { useApp } from './AppShell';
import { apiProxy } from '@/lib/api-client';
import { formatPrice } from '@/lib/currency';
import { getPropertyTypeLabel, getRentSuffix, getSizeUnit, resolveImageUrl } from '@/lib/property-helpers';

export function CompareClient() {
  const { compareItems, removeCompare, clearCompare, currency, locale, exchangeRates, dict } = useApp();
  const [details, setDetails] = useState<Property[]>([]);
  const [loading, setLoading] = useState(false);

  useEffect(() => {
    let active = true;
    if (compareItems.length === 0) {
      setDetails([]);
      return;
    }
    setLoading(true);
    Promise.all(
      compareItems.map((c) =>
        apiProxy<ApiResponse<Property>>(`properties/${encodeURIComponent(c.slug)}`).then((r) => r.data).catch(() => null)
      )
    )
      .then((res) => {
        if (!active) return;
        setDetails(res.filter((p): p is Property => Boolean(p)));
      })
      .finally(() => {
        if (active) setLoading(false);
      });
    return () => {
      active = false;
    };
  }, [compareItems]);

  if (compareItems.length === 0) {
    return (
      <div className="empty-state">
        <p>{dict.compareEmpty}</p>
        <Link href="/properties" className="btn btn-primary btn-sm" style={{ marginTop: '0.75rem' }}>
          {dict.navProperties}
        </Link>
      </div>
    );
  }

  return (
    <div>
      <div style={{ display: 'flex', justifyContent: 'flex-end', marginBottom: '1rem' }}>
        <button type="button" className="btn btn-secondary btn-sm" onClick={clearCompare}>
          <Trash2 size={14} /> {dict.compareClear}
        </button>
      </div>
      {loading && details.length === 0 ? (
        <p>{dict.loading}</p>
      ) : (
        <div className="card" style={{ overflowX: 'auto' }}>
          <table style={{ width: '100%', borderCollapse: 'collapse', minWidth: 640 }}>
            <thead>
              <tr>
                <th style={{ textAlign: 'left', padding: '0.9rem', width: 180, borderBottom: '1px solid var(--border)' }} />
                {details.map((p) => (
                  <th key={p.id} style={{ textAlign: 'left', padding: '0.9rem', borderBottom: '1px solid var(--border)', verticalAlign: 'top' }}>
                    <img
                      src={resolveImageUrl(p.first_image || p.outside_images?.[0]?.thumbnail)}
                      alt={p.name}
                      style={{ width: '100%', height: 140, objectFit: 'cover', borderRadius: 10, marginBottom: '0.5rem' }}
                    />
                    <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'flex-start', gap: '0.5rem' }}>
                      <Link href={`/properties/${p.slug}`} style={{ fontWeight: 700 }}>{p.name}</Link>
                      <button type="button" className="btn btn-ghost btn-sm" onClick={() => removeCompare(p.id)}>×</button>
                    </div>
                  </th>
                ))}
              </tr>
            </thead>
            <tbody>
              {[
                { label: dict.intentAll, render: (p: Property) => p.listing_intent === 'rent' ? dict.intentRent : dict.intentSale },
                { label: dict.verifiedBadge, render: (p: Property) => p.is_verified ? <span style={{ color: '#059669', display: 'inline-flex', alignItems: 'center', gap: 4 }}><BadgeCheck size={14} /> {dict.verifiedBadge}</span> : '-' },
                { label: dict.searchTypeLabel, render: (p: Property) => getPropertyTypeLabel(p.property_type, locale) },
                {
                  label: dict.searchPriceLabel,
                  render: (p: Property) => (
                    <strong>
                      {formatPrice(p.price, currency, locale, exchangeRates.rates)}
                      {p.listing_intent === 'rent' ? getRentSuffix(locale) : ''}
                    </strong>
                  ),
                },
                {
                  label: dict.pricePerUnit,
                  render: (p: Property) => `${formatPrice(p.price_per_unit, currency, locale, exchangeRates.rates)}/${getSizeUnit(p.property_type, locale)}`,
                },
                { label: dict.propertySize, render: (p: Property) => `${p.property_size} ${getSizeUnit(p.property_type, locale)}` },
                { label: dict.bedrooms, render: (p: Property) => p.bedrooms },
                { label: dict.bathrooms, render: (p: Property) => p.bathrooms },
                { label: dict.floors, render: (p: Property) => p.floors },
                { label: dict.parking, render: (p: Property) => p.parking_spaces },
                { label: dict.yearBuilt, render: (p: Property) => p.year_built ?? '-' },
                { label: dict.searchProvinceLabel, render: (p: Property) => [p.district, p.province].filter(Boolean).join(', ') },
                { label: dict.furniture, render: (p: Property) => p.furniture.length ? p.furniture.join(', ') : '-' },
                { label: dict.centralServices, render: (p: Property) => p.central_services.length ? p.central_services.join(', ') : '-' },
              ].map((row) => (
                <tr key={row.label}>
                  <td style={{ padding: '0.7rem 0.9rem', borderBottom: '1px solid var(--border)', color: 'var(--text-muted)', fontWeight: 600 }}>
                    {row.label}
                  </td>
                  {details.map((p) => (
                    <td key={p.id} style={{ padding: '0.7rem 0.9rem', borderBottom: '1px solid var(--border)' }}>
                      {row.render(p)}
                    </td>
                  ))}
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}
    </div>
  );
}
