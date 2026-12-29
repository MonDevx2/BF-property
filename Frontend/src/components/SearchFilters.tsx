'use client';

import React, { useState } from 'react';
import { useRouter } from 'next/navigation';
import { RotateCcw, Search } from 'lucide-react';
import type { SearchFiltersState } from '@/lib/types';
import { useApp } from './AppShell';
import { THAI_PROVINCES } from '@/lib/provinces';
import { buildSearchQuery } from '@/lib/property-helpers';
import styles from './SearchFilters.module.css';

interface SearchFiltersProps {
  initialFilters: SearchFiltersState;
  onSubmitOverride?: (filters: SearchFiltersState) => void;
}

export function SearchFilters({ initialFilters, onSubmitOverride }: SearchFiltersProps) {
  const router = useRouter();
  const { dict } = useApp();
  const [form, setForm] = useState<SearchFiltersState>({
    q: initialFilters.q ?? '',
    property_type: initialFilters.property_type ?? '',
    province: initialFilters.province ?? '',
    min_price: initialFilters.min_price ?? '',
    max_price: initialFilters.max_price ?? '',
    min_size: initialFilters.min_size ?? '',
    max_size: initialFilters.max_size ?? '',
    family_size: initialFilters.family_size ?? '',
    bedrooms: initialFilters.bedrooms ?? '',
    bathrooms: initialFilters.bathrooms ?? '',
    parking_spaces: initialFilters.parking_spaces ?? '',
    has_furniture: initialFilters.has_furniture ?? '',
    sort: initialFilters.sort ?? 'newest',
  });

  const update = (key: keyof SearchFiltersState, value: string) => {
    setForm((prev) => ({ ...prev, [key]: value }));
  };

  const apply = (e: React.FormEvent) => {
    e.preventDefault();
    const next = { ...form, page: '1' };
    if (onSubmitOverride) {
      onSubmitOverride(next);
      return;
    }
    const qs = buildSearchQuery(next);
    router.push(`/properties${qs ? `?${qs}` : ''}`);
  };

  const reset = () => {
    const empty: SearchFiltersState = { sort: 'newest', page: '1' };
    setForm({
      q: '',
      property_type: '',
      province: '',
      min_price: '',
      max_price: '',
      min_size: '',
      max_size: '',
      family_size: '',
      bedrooms: '',
      bathrooms: '',
      parking_spaces: '',
      has_furniture: '',
      sort: 'newest',
    });
    if (onSubmitOverride) {
      onSubmitOverride(empty);
      return;
    }
    router.push('/properties');
  };

  return (
    <form className={`card ${styles.panel}`} onSubmit={apply}>
      <div className={styles.header}>
        <h3>{dict.filterTitle}</h3>
        <button type="button" className="btn btn-ghost btn-sm" onClick={reset}>
          <RotateCcw size={14} />
          <span>{dict.filterClear}</span>
        </button>
      </div>

      <div className={styles.grid}>
        <label className="field">
          <span className="field-label">{dict.searchButton}</span>
          <input
            type="text"
            className="input"
            placeholder={dict.searchKeywordPlaceholder}
            value={form.q ?? ''}
            onChange={(e) => update('q', e.target.value)}
          />
        </label>

        <label className="field">
          <span className="field-label">{dict.searchTypeLabel}</span>
          <select
            className="select"
            value={form.property_type ?? ''}
            onChange={(e) => update('property_type', e.target.value)}
          >
            <option value="">{dict.searchAllTypes}</option>
            <option value="1">{dict.typeSingleHouse}</option>
            <option value="2">{dict.typeTownhouse}</option>
            <option value="3">{dict.typeCondo}</option>
          </select>
        </label>

        <label className="field">
          <span className="field-label">{dict.searchProvinceLabel}</span>
          <select
            className="select"
            value={form.province ?? ''}
            onChange={(e) => update('province', e.target.value)}
          >
            <option value="">{dict.searchAllProvinces}</option>
            {THAI_PROVINCES.map((p) => (
              <option key={p} value={p}>{p}</option>
            ))}
          </select>
        </label>

        <label className="field">
          <span className="field-label">{dict.sortLabel}</span>
          <select
            className="select"
            value={form.sort ?? 'newest'}
            onChange={(e) => update('sort', e.target.value)}
          >
            <option value="newest">{dict.sortNewest}</option>
            <option value="popular">{dict.sortPopular}</option>
            <option value="price_asc">{dict.sortPriceAsc}</option>
            <option value="price_desc">{dict.sortPriceDesc}</option>
            <option value="name_asc">{dict.sortNameAsc}</option>
            <option value="name_desc">{dict.sortNameDesc}</option>
          </select>
        </label>

        <label className="field">
          <span className="field-label">{dict.filterMinPrice}</span>
          <input
            type="number"
            min={0}
            className="input"
            value={form.min_price ?? ''}
            onChange={(e) => update('min_price', e.target.value)}
          />
        </label>

        <label className="field">
          <span className="field-label">{dict.filterMaxPrice}</span>
          <input
            type="number"
            min={0}
            className="input"
            value={form.max_price ?? ''}
            onChange={(e) => update('max_price', e.target.value)}
          />
        </label>

        <label className="field">
          <span className="field-label">{dict.filterMinSize}</span>
          <input
            type="number"
            min={0}
            className="input"
            value={form.min_size ?? ''}
            onChange={(e) => update('min_size', e.target.value)}
          />
        </label>

        <label className="field">
          <span className="field-label">{dict.filterMaxSize}</span>
          <input
            type="number"
            min={0}
            className="input"
            value={form.max_size ?? ''}
            onChange={(e) => update('max_size', e.target.value)}
          />
        </label>

        <label className="field">
          <span className="field-label">{dict.filterFamilySize}</span>
          <select
            className="select"
            value={form.family_size ?? ''}
            onChange={(e) => update('family_size', e.target.value)}
          >
            <option value="">{dict.searchAnyBedrooms}</option>
            <option value="1">2-4</option>
            <option value="2">5-8</option>
            <option value="3">8+</option>
          </select>
        </label>

        <label className="field">
          <span className="field-label">{dict.searchBedroomsLabel}</span>
          <select
            className="select"
            value={form.bedrooms ?? ''}
            onChange={(e) => update('bedrooms', e.target.value)}
          >
            <option value="">{dict.searchAnyBedrooms}</option>
            {[1, 2, 3, 4, 5].map((n) => (
              <option key={n} value={String(n)}>{n}+</option>
            ))}
          </select>
        </label>

        <label className="field">
          <span className="field-label">{dict.filterBathrooms}</span>
          <select
            className="select"
            value={form.bathrooms ?? ''}
            onChange={(e) => update('bathrooms', e.target.value)}
          >
            <option value="">{dict.searchAnyBedrooms}</option>
            {[1, 2, 3, 4, 5].map((n) => (
              <option key={n} value={String(n)}>{n}+</option>
            ))}
          </select>
        </label>

        <label className="field">
          <span className="field-label">{dict.filterParking}</span>
          <select
            className="select"
            value={form.parking_spaces ?? ''}
            onChange={(e) => update('parking_spaces', e.target.value)}
          >
            <option value="">{dict.searchAnyBedrooms}</option>
            {[1, 2, 3, 4].map((n) => (
              <option key={n} value={String(n)}>{n}+</option>
            ))}
          </select>
        </label>
      </div>

      <div className={styles.footer}>
        <label className={styles.checkbox}>
          <input
            type="checkbox"
            checked={form.has_furniture === 'true'}
            onChange={(e) => update('has_furniture', e.target.checked ? 'true' : '')}
          />
          <span>{dict.filterFurnitureOnly}</span>
        </label>

        <button type="submit" className="btn btn-primary">
          <Search size={16} />
          <span>{dict.filterApply}</span>
        </button>
      </div>
    </form>
  );
}
