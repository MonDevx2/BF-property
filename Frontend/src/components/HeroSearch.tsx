'use client';

import React, { useState } from 'react';
import { useRouter } from 'next/navigation';
import { Search } from 'lucide-react';
import { useApp } from './AppShell';
import { THAI_PROVINCES } from '@/lib/provinces';
import styles from './HeroSearch.module.css';

export function HeroSearch() {
  const router = useRouter();
  const { dict } = useApp();
  const [propertyType, setPropertyType] = useState('');
  const [province, setProvince] = useState('');
  const [priceRange, setPriceRange] = useState('');
  const [bedrooms, setBedrooms] = useState('');

  const handleSubmit = (e: React.FormEvent) => {
    e.preventDefault();
    const params = new URLSearchParams();
    if (propertyType) params.set('property_type', propertyType);
    if (province) params.set('province', province);
    if (bedrooms) params.set('bedrooms', bedrooms);
    if (priceRange === '1') {
      params.set('max_price', '2000000');
    } else if (priceRange === '2') {
      params.set('min_price', '2000000');
      params.set('max_price', '5000000');
    } else if (priceRange === '3') {
      params.set('min_price', '5000000');
      params.set('max_price', '10000000');
    } else if (priceRange === '4') {
      params.set('min_price', '10000000');
    }
    router.push(`/properties${params.toString() ? `?${params.toString()}` : ''}`);
  };

  return (
    <form className={styles.box} onSubmit={handleSubmit}>
      <label className={styles.cell}>
        <span className={styles.label}>{dict.searchTypeLabel}</span>
        <select className="select" value={propertyType} onChange={(e) => setPropertyType(e.target.value)}>
          <option value="">{dict.searchAllTypes}</option>
          <option value="1">{dict.typeSingleHouse}</option>
          <option value="2">{dict.typeTownhouse}</option>
          <option value="3">{dict.typeCondo}</option>
        </select>
      </label>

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
          <option value="1">≤ 2M</option>
          <option value="2">2M – 5M</option>
          <option value="3">5M – 10M</option>
          <option value="4">&gt; 10M</option>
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
  );
}
