'use client';

import React, { useState } from 'react';
import Link from 'next/link';
import { useRouter } from 'next/navigation';
import { MapPin, Search } from 'lucide-react';
import { useApp } from './AppShell';
import { THAI_PROVINCES } from '@/lib/provinces';
import { formatPriceCompact } from '@/lib/currency';
import styles from './HeroSearch.module.css';

const QUICK_PROVINCES = [
  { name: 'กรุงเทพมหานคร', th: 'กรุงเทพฯ', en: 'Bangkok', zh: '曼谷' },
  { name: 'เชียงใหม่', th: 'เชียงใหม่', en: 'Chiang Mai', zh: '清迈' },
  { name: 'ชลบุรี', th: 'ชลบุรี', en: 'Chonburi', zh: '春武里' },
  { name: 'ภูเก็ต', th: 'ภูเก็ต', en: 'Phuket', zh: '普吉' },
  { name: 'เชียงราย', th: 'เชียงราย', en: 'Chiang Rai', zh: '清莱' },
];

export function HeroSearch() {
  const router = useRouter();
  const { dict, locale, currency, exchangeRates } = useApp();
  const [intent, setIntent] = useState<'' | 'sale' | 'rent'>('');
  const [propertyType, setPropertyType] = useState('');
  const [province, setProvince] = useState('');
  const [priceRange, setPriceRange] = useState('');
  const [bedrooms, setBedrooms] = useState('');

  const compact = (thb: number) => formatPriceCompact(thb, currency, exchangeRates.rates);

  const handleSubmit = (e: React.FormEvent) => {
    e.preventDefault();
    const params = new URLSearchParams();
    if (intent) params.set('listing_intent', intent);
    if (propertyType) params.set('property_type', propertyType);
    if (province) params.set('province', province);
    if (bedrooms) params.set('bedrooms', bedrooms);
    if (intent === 'rent') {
      if (priceRange === '1') params.set('max_price', '15000');
      else if (priceRange === '2') { params.set('min_price', '15000'); params.set('max_price', '30000'); }
      else if (priceRange === '3') { params.set('min_price', '30000'); params.set('max_price', '60000'); }
      else if (priceRange === '4') params.set('min_price', '60000');
    } else {
      if (priceRange === '1') params.set('max_price', '2000000');
      else if (priceRange === '2') { params.set('min_price', '2000000'); params.set('max_price', '5000000'); }
      else if (priceRange === '3') { params.set('min_price', '5000000'); params.set('max_price', '10000000'); }
      else if (priceRange === '4') params.set('min_price', '10000000');
    }
    router.push(`/properties${params.toString() ? `?${params.toString()}` : ''}`);
  };

  const typeTabs = [
    { value: '', label: dict.searchAllTypes },
    { value: '1', label: dict.typeSingleHouse },
    { value: '2', label: dict.typeTownhouse },
    { value: '3', label: dict.typeCondo },
  ];

  return (
    <div className={styles.wrap}>
      <div style={{ display: 'flex', gap: '0.45rem', flexWrap: 'wrap', marginBottom: '0.55rem' }}>
        {([
          { value: '' as const, label: dict.intentAll },
          { value: 'sale' as const, label: dict.intentSale },
          { value: 'rent' as const, label: dict.intentRent },
        ]).map((opt) => (
          <button
            key={opt.value || 'all-intent'}
            type="button"
            className={`btn btn-sm ${intent === opt.value ? 'btn-accent' : 'btn-secondary'}`}
            onClick={() => {
              setIntent(opt.value);
              setPriceRange('');
            }}
          >
            {opt.label}
          </button>
        ))}
      </div>

      <div className={styles.typeTabs} role="tablist" aria-label={dict.searchTypeLabel}>
        {typeTabs.map((t) => (
          <button
            key={t.value || 'all'}
            type="button"
            role="tab"
            aria-selected={propertyType === t.value}
            className={`${styles.typeTab} ${propertyType === t.value ? styles.typeTabActive : ''}`}
            onClick={() => setPropertyType(t.value)}
          >
            {t.label}
          </button>
        ))}
      </div>

      <form className={styles.box} onSubmit={handleSubmit}>
        <label className={styles.cell}>
          <span className={styles.label}>{dict.searchProvinceLabel}</span>
          <select className="select" value={province} onChange={(e) => setProvince(e.target.value)}>
            <option value="">{dict.searchAllProvinces}</option>
            {THAI_PROVINCES.map((p) => (
              <option key={p} value={p}>{p}</option>
            ))}
          </select>
        </label>

        <label className={styles.cell}>
          <span className={styles.label}>{dict.searchPriceLabel}</span>
          <select className="select" value={priceRange} onChange={(e) => setPriceRange(e.target.value)}>
            <option value="">{dict.searchAllPrices}</option>
            {intent === 'rent' ? (
              <>
                <option value="1">≤ {compact(15_000)}</option>
                <option value="2">{compact(15_000)} – {compact(30_000)}</option>
                <option value="3">{compact(30_000)} – {compact(60_000)}</option>
                <option value="4">&gt; {compact(60_000)}</option>
              </>
            ) : (
              <>
                <option value="1">≤ {compact(2_000_000)}</option>
                <option value="2">{compact(2_000_000)} – {compact(5_000_000)}</option>
                <option value="3">{compact(5_000_000)} – {compact(10_000_000)}</option>
                <option value="4">&gt; {compact(10_000_000)}</option>
              </>
            )}
          </select>
        </label>

        <label className={styles.cell}>
          <span className={styles.label}>{dict.searchBedroomsLabel}</span>
          <select className="select" value={bedrooms} onChange={(e) => setBedrooms(e.target.value)}>
            <option value="">{dict.searchAnyBedrooms}</option>
            <option value="1">1+</option>
            <option value="2">2+</option>
            <option value="3">3+</option>
            <option value="4">4+</option>
          </select>
        </label>

        <button type="submit" className={`btn btn-primary ${styles.submitBtn}`}>
          <Search size={18} />
          <span>{dict.searchButton}</span>
        </button>
      </form>

      <div className={styles.quickRow}>
        <span className={styles.quickLabel}>
          <MapPin size={13} /> {dict.quickLocations}:
        </span>
        {QUICK_PROVINCES.map((p) => (
          <Link
            key={p.name}
            href={`/properties?province=${encodeURIComponent(p.name)}`}
            className={styles.quickChip}
          >
            {locale === 'en' ? p.en : locale === 'zh' ? p.zh : p.th}
          </Link>
        ))}
      </div>
    </div>
  );
}
