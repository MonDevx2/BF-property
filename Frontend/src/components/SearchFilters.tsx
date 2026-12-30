'use client';

import React, { useMemo, useState } from 'react';
import { useRouter } from 'next/navigation';
import { BookmarkPlus, RotateCcw, Search, SlidersHorizontal, X } from 'lucide-react';
import type { SearchFiltersState, TransitStation } from '@/lib/types';
import { useApp } from './AppShell';
import { THAI_PROVINCES } from '@/lib/provinces';
import { buildSearchQuery } from '@/lib/property-helpers';
import { apiProxy } from '@/lib/api-client';
import styles from './SearchFilters.module.css';

interface SearchFiltersProps {
  initialFilters: SearchFiltersState;
  transitStations?: TransitStation[];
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
  'verified_only',
  'transit_station',
];

export function SearchFilters({ initialFilters, transitStations = [], onSubmitOverride }: SearchFiltersProps) {
  const router = useRouter();
  const { user, dict, locale, toast } = useApp();
  const [form, setForm] = useState<SearchFiltersState>({
    q: initialFilters.q ?? '',
    property_type: initialFilters.property_type ?? '',
    listing_intent: initialFilters.listing_intent ?? '',
    verified_only: initialFilters.verified_only ?? '',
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
    min_lat: initialFilters.min_lat ?? '',
    max_lat: initialFilters.max_lat ?? '',
    min_lng: initialFilters.min_lng ?? '',
    max_lng: initialFilters.max_lng ?? '',
    transit_station: initialFilters.transit_station ?? '',
    center_lat: initialFilters.center_lat ?? '',
    center_lng: initialFilters.center_lng ?? '',
    radius_km: initialFilters.radius_km ?? '1.5',
    view: initialFilters.view ?? '',
    sort: initialFilters.sort ?? 'newest',
  });

  const [saveOpen, setSaveOpen] = useState(false);
  const [saveName, setSaveName] = useState('');
  const [savingSearch, setSavingSearch] = useState(false);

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
    const viewSuffix = next.view ? `${qs ? '&' : ''}view=${encodeURIComponent(next.view)}` : '';
    router.push(`/properties${qs || viewSuffix ? `?${qs}${viewSuffix}` : ''}`);
  };

  const apply = (e: React.FormEvent) => {
    e.preventDefault();
    submitState(form);
  };

  const reset = () => {
    const empty: SearchFiltersState = {
      q: '',
      property_type: '',
      listing_intent: '',
      verified_only: '',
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
      min_lat: '',
      max_lat: '',
      min_lng: '',
      max_lng: '',
      transit_station: '',
      center_lat: '',
      center_lng: '',
      radius_km: '1.5',
      view: form.view,
      sort: 'newest',
    };
    setForm(empty);
    submitState({ sort: 'newest', page: '1', view: form.view });
  };

  const clearOne = (key: keyof SearchFiltersState) => {
    const next = { ...form, [key]: '' };
    setForm(next);
    submitState(next);
  };

  const handleSaveSearch = async () => {
    if (!user) {
      router.push('/auth/signin');
      return;
    }
    if (!saveName.trim()) return;
    setSavingSearch(true);
    try {
      const filtersPayload: Record<string, string> = {};
      Object.entries(form).forEach(([k, v]) => {
        if (k === 'view' || k === 'page' || k === 'limit' || k === 'sort') return;
        if (v) filtersPayload[k] = v;
      });
      await apiProxy('saved-searches', {
        method: 'POST',
        body: JSON.stringify({
          name: saveName.trim(),
          filters: filtersPayload,
          notify_email: true,
        }),
      });
      setSaveName('');
      setSaveOpen(false);
      toast(dict.savedSearchesTitle, 'success');
    } catch {
      toast(dict.contactError, 'error');
    } finally {
      setSavingSearch(false);
    }
  };

  const activeChips: Array<{ key: keyof SearchFiltersState; label: string }> = [];
  if (form.listing_intent) {
    activeChips.push({
      key: 'listing_intent',
      label: form.listing_intent === 'rent' ? dict.intentRent : dict.intentSale,
    });
  }
  if (form.verified_only === 'true') activeChips.push({ key: 'verified_only', label: dict.verifiedBadge });
  if (form.q) activeChips.push({ key: 'q', label: `"${form.q}"` });
  if (form.province) activeChips.push({ key: 'province', label: form.province });
  if (form.transit_station) {
    const st = transitStations.find((s) => s.code === form.transit_station);
    const label = st ? `${locale === 'th' ? st.name_th : st.name_en} (${form.radius_km || '1.5'} km)` : form.transit_station;
    activeChips.push({ key: 'transit_station', label });
  }
  if (form.center_lat && form.center_lng) {
    activeChips.push({ key: 'center_lat', label: `Radius ${form.radius_km || '3'} km` });
  }
  if (form.min_price) activeChips.push({ key: 'min_price', label: `≥ ฿${Number(form.min_price).toLocaleString()}` });
  if (form.max_price) activeChips.push({ key: 'max_price', label: `≤ ฿${Number(form.max_price).toLocaleString()}` });
  if (form.bedrooms) activeChips.push({ key: 'bedrooms', label: `${dict.bedrooms}: ${form.bedrooms}+` });
  if (form.bathrooms) activeChips.push({ key: 'bathrooms', label: `${dict.bathrooms}: ${form.bathrooms}+` });
  if (form.parking_spaces) activeChips.push({ key: 'parking_spaces', label: `${dict.parking}: ${form.parking_spaces}+` });
  if (form.has_furniture === 'true') activeChips.push({ key: 'has_furniture', label: dict.filterFurnitureOnly });
  if (form.min_lat || form.max_lat) activeChips.push({ key: 'min_lat', label: dict.viewMap });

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

        <div style={{ display: 'flex', gap: '0.45rem', flexWrap: 'wrap' }}>
          <button
            type="button"
            className="btn btn-secondary btn-sm"
            onClick={() => setSaveOpen((v) => !v)}
          >
            <BookmarkPlus size={14} />
            <span>{dict.saveSearch}</span>
          </button>
          <button type="button" className="btn btn-ghost btn-sm" onClick={reset}>
            <RotateCcw size={14} />
            <span>{dict.filterClear}</span>
          </button>
        </div>
      </div>

      {saveOpen ? (
        <div style={{ display: 'flex', gap: '0.5rem', flexWrap: 'wrap', padding: '0.6rem', background: 'var(--surface-alt)', borderRadius: 10 }}>
          <input
            className="input"
            style={{ flex: 1, minWidth: 220 }}
            placeholder={dict.savedSearchNamePlaceholder}
            value={saveName}
            onChange={(e) => setSaveName(e.target.value)}
          />
          <button type="button" className="btn btn-primary btn-sm" disabled={savingSearch} onClick={() => void handleSaveSearch()}>
            {savingSearch ? dict.loading : dict.confirm}
          </button>
          <button type="button" className="btn btn-ghost btn-sm" onClick={() => setSaveOpen(false)}>
            {dict.cancel}
          </button>
        </div>
      ) : null}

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
          aria-label="Listing intent"
          className="select"
          value={form.listing_intent ?? ''}
          onChange={(e) => update('listing_intent', e.target.value)}
        >
          <option value="">{dict.intentAll}</option>
          <option value="sale">{dict.intentSale}</option>
          <option value="rent">{dict.intentRent}</option>
        </select>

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
              <input type="number" min={0} className="input" value={form.min_price ?? ''} onChange={(e) => update('min_price', e.target.value)} />
            </label>
            <label className="field">
              <span className="field-label">{dict.filterMaxPrice}</span>
              <input type="number" min={0} className="input" value={form.max_price ?? ''} onChange={(e) => update('max_price', e.target.value)} />
            </label>
            <label className="field">
              <span className="field-label">{dict.filterMinSize}</span>
              <input type="number" min={0} className="input" value={form.min_size ?? ''} onChange={(e) => update('min_size', e.target.value)} />
            </label>
            <label className="field">
              <span className="field-label">{dict.filterMaxSize}</span>
              <input type="number" min={0} className="input" value={form.max_size ?? ''} onChange={(e) => update('max_size', e.target.value)} />
            </label>
            <label className="field">
              <span className="field-label">{dict.filterFamilySize}</span>
              <select className="select" value={form.family_size ?? ''} onChange={(e) => update('family_size', e.target.value)}>
                <option value="">{dict.searchAnyBedrooms}</option>
                <option value="1">2-4</option>
                <option value="2">5-8</option>
                <option value="3">8+</option>
              </select>
            </label>
            <label className="field">
              <span className="field-label">{dict.searchBedroomsLabel}</span>
              <select className="select" value={form.bedrooms ?? ''} onChange={(e) => update('bedrooms', e.target.value)}>
                <option value="">{dict.searchAnyBedrooms}</option>
                {[1, 2, 3, 4, 5].map((n) => <option key={n} value={String(n)}>{n}+</option>)}
              </select>
            </label>
            <label className="field">
              <span className="field-label">{dict.filterBathrooms}</span>
              <select className="select" value={form.bathrooms ?? ''} onChange={(e) => update('bathrooms', e.target.value)}>
                <option value="">{dict.searchAnyBedrooms}</option>
                {[1, 2, 3, 4, 5].map((n) => <option key={n} value={String(n)}>{n}+</option>)}
              </select>
            </label>
            <label className="field">
              <span className="field-label">{dict.filterParking}</span>
              <select className="select" value={form.parking_spaces ?? ''} onChange={(e) => update('parking_spaces', e.target.value)}>
                <option value="">{dict.searchAnyBedrooms}</option>
                {[1, 2, 3, 4].map((n) => <option key={n} value={String(n)}>{n}+</option>)}
              </select>
            </label>
            {transitStations.length > 0 ? (
              <>
                <label className="field">
                  <span className="field-label">{dict.transitStationLabel}</span>
                  <select
                    aria-label={dict.transitStationLabel}
                    className="select"
                    value={form.transit_station ?? ''}
                    onChange={(e) =>
                      setForm((prev) => ({
                        ...prev,
                        transit_station: e.target.value,
                        center_lat: '',
                        center_lng: '',
                      }))
                    }
                  >
                    <option value="">{dict.transitAllStations}</option>
                    {transitStations.map((st) => (
                      <option key={st.code} value={st.code}>
                        {locale === 'th' ? `${st.name_th} (${st.line_name})` : `${st.name_en} (${st.line_name})`}
                      </option>
                    ))}
                  </select>
                </label>
                <label className="field">
                  <span className="field-label">{dict.transitRadiusLabel}</span>
                  <select
                    aria-label={dict.transitRadiusLabel}
                    className="select"
                    value={form.radius_km ?? '1.5'}
                    onChange={(e) => update('radius_km', e.target.value)}
                  >
                    <option value="0.5">0.5 km</option>
                    <option value="1">1 km</option>
                    <option value="1.5">1.5 km</option>
                    <option value="3">3 km</option>
                    <option value="5">5 km</option>
                    <option value="10">10 km</option>
                  </select>
                </label>
              </>
            ) : null}
          </div>

          <div className={styles.footer} style={{ display: 'flex', gap: '1rem', flexWrap: 'wrap' }}>
            <label className={styles.checkbox}>
              <input
                type="checkbox"
                checked={form.has_furniture === 'true'}
                onChange={(e) => update('has_furniture', e.target.checked ? 'true' : '')}
              />
              <span>{dict.filterFurnitureOnly}</span>
            </label>
            <label className={styles.checkbox}>
              <input
                type="checkbox"
                checked={form.verified_only === 'true'}
                onChange={(e) => update('verified_only', e.target.checked ? 'true' : '')}
              />
              <span>{dict.verifiedOnly}</span>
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
              onClick={() => {
                if (chip.key === 'min_lat') {
                  const next = { ...form, min_lat: '', max_lat: '', min_lng: '', max_lng: '' };
                  setForm(next);
                  submitState(next);
                } else if (chip.key === 'transit_station') {
                  const next = { ...form, transit_station: '', radius_km: '' };
                  setForm(next);
                  submitState(next);
                } else if (chip.key === 'center_lat') {
                  const next = { ...form, center_lat: '', center_lng: '', radius_km: '' };
                  setForm(next);
                  submitState(next);
                } else {
                  clearOne(chip.key);
                }
              }}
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
