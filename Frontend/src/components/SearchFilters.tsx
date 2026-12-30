'use client';

import React, { useMemo, useState } from 'react';
import { useRouter } from 'next/navigation';
import { RotateCcw, Search, SlidersHorizontal, X } from 'lucide-react';
import type { SearchFiltersState } from '@/lib/types';
import { useApp } from './AppShell';
import { THAI_PROVINCES } from '@/lib/provinces';
import { buildSearchQuery } from '@/lib/property-helpers';
import styles from './SearchFilters.module.css';

interface SearchFiltersProps {
  initialFilters: SearchFiltersState;
  onSubmitOverride?: (filters: SearchFiltersState) => void;
}

const ADVANCED_KEYS: Array<keyof SearchFiltersState> = [
  'min_price',
  'max_price',
  'min_size',
  'max_size',
  'family_size',
  'bedrooms',
  'bathrooms',
  'parking_spaces',
  'has_furniture',
];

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

  const initialAdvancedCount = ADVANCED_KEYS.filter((k) => Boolean(initialFilters[k])).length;
  const [showAdvanced, setShowAdvanced] = useState(initialAdvancedCount > 0);

  const activeAdvancedCount = useMemo(
    () => ADVANCED_KEYS.filter((k) => Boolean(form[k])).length,
    [form]
  );

  const update = (key: keyof SearchFiltersState, value: string) => {
    setForm((prev) => ({ ...prev, [key]: value }));
  };

  const submitState = (next: SearchFiltersState) => {
    const clean = { ...next, page: '1' };
    if (onSubmitOverride) {
      onSubmitOverride(clean);
      return;
    }
    const qs = buildSearchQuery(clean);
    router.push(`/properties${qs ? `?${qs}` : ''}`);
  };

  const apply = (e: React.FormEvent) => {
    e.preventDefault();
    submitState(form);
  };

  const reset = () => {
    const empty: SearchFiltersState = {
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
    };
    setForm(empty);
    submitState({ sort: 'newest', page: '1' });
  };

  const clearOne = (key: keyof SearchFiltersState) => {
    const next = { ...form, [key]: '' };
    setForm(next);
    submitState(next);
  };

  const activeChips: Array<{ key: keyof SearchFiltersState; label: string }> = [];
  if (form.q) activeChips.push({ key: 'q', label: `"${form.q}"` });
  if (form.province) activeChips.push({ key: 'province', label: form.province });
  if (form.min_price) activeChips.push({ key: 'min_price', label: `≥ ฿${Number(form.min_price).toLocaleString()}` });
  if (form.max_price) activeChips.push({ key: 'max_price', label: `≤ ฿${Number(form.max_price).toLocaleString()}` });
  if (form.min_size) activeChips.push({ key: 'min_size', label: `${dict.filterMinSize}: ${form.min_size}` });
  if (form.max_size) activeChips.push({ key: 'max_size', label: `${dict.filterMaxSize}: ${form.max_size}` });
  if (form.bedrooms) activeChips.push({ key: 'bedrooms', label: `${dict.bedrooms}: ${form.bedrooms}+` });
  if (form.bathrooms) activeChips.push({ key: 'bathrooms', label: `${dict.bathrooms}: ${form.bathrooms}+` });
  if (form.parking_spaces) activeChips.push({ key: 'parking_spaces', label: `${dict.parking}: ${form.parking_spaces}+` });
  if (form.family_size) {
    const fam = form.family_size === '1' ? '2-4' : form.family_size === '2' ? '5-8' : '8+';
    activeChips.push({ key: 'family_size', label: `${dict.filterFamilySize}: ${fam}` });
  }
  if (form.has_furniture === 'true') activeChips.push({ key: 'has_furniture', label: dict.filterFurnitureOnly });

  const typeOptions = [
    { value: '', label: dict.searchAllTypes },
    { value: '1', label: dict.typeSingleHouse },
    { value: '2', label: dict.typeTownhouse },
    { value: '3', label: dict.typeCondo },
  ];

  return (
    <form className={`card ${styles.panel}`} onSubmit={apply}>
      <div className={styles.topRow}>
        <div className={styles.typePills} role="group" aria-label={dict.searchTypeLabel}>
          {typeOptions.map((opt) => (
            <button
              key={opt.value || 'all'}
              type="button"
              className={`${styles.typePill} ${(form.property_type ?? '') === opt.value ? styles.typePillActive : ''}`}
              onClick={() => update('property_type', opt.value)}
            >
              {opt.label}
            </button>
          ))}
        </div>

        <button type="button" className="btn btn-ghost btn-sm" onClick={reset}>
          <RotateCcw size={14} />
          <span>{dict.filterClear}</span>
        </button>
      </div>

      <div className={styles.primaryBar}>
        <div className={styles.searchWrap}>
          <Search size={16} className={styles.searchIcon} />
          <input
            type="text"
            aria-label={dict.searchButton}
            className={`input ${styles.searchInput}`}
            placeholder={dict.searchKeywordPlaceholder}
            value={form.q ?? ''}
            onChange={(e) => update('q', e.target.value)}
          />
        </div>

        <select
          aria-label={dict.searchProvinceLabel}
          className="select"
          value={form.province ?? ''}
          onChange={(e) => update('province', e.target.value)}
        >
          <option value="">{dict.searchAllProvinces}</option>
          {THAI_PROVINCES.map((p) => (
            <option key={p} value={p}>{p}</option>
          ))}
        </select>

        <select
          aria-label={dict.sortLabel}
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

        <button
          type="button"
          className={`btn btn-secondary ${styles.toggleBtn}`}
          aria-expanded={showAdvanced}
          onClick={() => setShowAdvanced((v) => !v)}
        >
          <SlidersHorizontal size={15} />
          <span>{showAdvanced ? dict.lessFilters : dict.moreFilters}</span>
          {activeAdvancedCount > 0 ? <span className={styles.countBadge}>{activeAdvancedCount}</span> : null}
        </button>

        <button type="submit" className={`btn btn-primary ${styles.applyBtn}`}>
          <Search size={15} />
          <span>{dict.filterApply}</span>
        </button>
      </div>

      {showAdvanced ? (
        <div className={styles.advancedDrawer}>
          <div className={styles.grid}>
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
          </div>
        </div>
      ) : null}

      {activeChips.length > 0 ? (
        <div className={styles.activeRow}>
          <span className={styles.activeLabel}>{dict.activeFilters}:</span>
          {activeChips.map((chip) => (
            <button
              key={chip.key}
              type="button"
              className={styles.activeChip}
              onClick={() => clearOne(chip.key)}
            >
              <span>{chip.label}</span>
              <X size={13} />
            </button>
          ))}
        </div>
      ) : null}
    </form>
  );
}
