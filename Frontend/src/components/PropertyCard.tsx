'use client';

import React, { useState } from 'react';
import Link from 'next/link';
import { Bath, BedDouble, Car, Heart, MapPin, Maximize2 } from 'lucide-react';
import type { Property } from '@/lib/types';
import { useApp } from './AppShell';
import { formatPrice } from '@/lib/currency';
import {
  getPropertyTypeLabel,
  getSizeUnit,
  getStatusMeta,
  resolveImageUrl,
} from '@/lib/property-helpers';
import { apiProxy } from '@/lib/api-client';
import styles from './PropertyCard.module.css';

interface PropertyCardProps {
  property: Property;
  onFavoriteChanged?: (propertyId: string, isFavorite: boolean) => void;
  footerActions?: React.ReactNode;
}

export function PropertyCard({ property, onFavoriteChanged, footerActions }: PropertyCardProps) {
  const { user, locale, currency, exchangeRates, dict, toast } = useApp();
  const [favorite, setFavorite] = useState(property.is_favorite);
  const [busy, setBusy] = useState(false);

  const statusMeta = getStatusMeta(property.status, locale);
  const typeLabel = getPropertyTypeLabel(property.property_type, locale);
  const unit = getSizeUnit(property.property_type, locale);
  const imageSrc = resolveImageUrl(
    property.first_image || property.outside_images?.[0]?.original || property.inside_images?.[0]?.original
  );

  const toggleFavorite = async (e: React.MouseEvent) => {
    e.preventDefault();
    e.stopPropagation();
    if (!user) {
      toast(dict.signInTitle, 'info');
      return;
    }
    if (busy) return;
    const next = !favorite;
    setFavorite(next);
    setBusy(true);
    try {
      await apiProxy(`favorites/${property.id}`, {
        method: next ? 'POST' : 'DELETE',
      });
      onFavoriteChanged?.(property.id, next);
      toast(next ? dict.addToFavorite : dict.removeFromFavorite, 'success');
    } catch {
      setFavorite(!next);
      toast(dict.contactError, 'error');
    } finally {
      setBusy(false);
    }
  };

  return (
    <article className={`card ${styles.card}`}>
      <Link href={`/properties/${property.slug}`} className={styles.mediaWrap}>
        <img src={imageSrc} alt={property.name} className={styles.media} loading="lazy" />
        <div className={styles.topBadges}>
          <span className={`badge badge-${statusMeta.variant}`}>{statusMeta.label}</span>
          <span className="badge badge-type">{typeLabel}</span>
        </div>
        <button
          type="button"
          className={`${styles.favBtn} ${favorite ? styles.favActive : ''}`}
          aria-label={favorite ? dict.removeFromFavorite : dict.addToFavorite}
          onClick={toggleFavorite}
          disabled={busy}
        >
          <Heart size={17} fill={favorite ? 'currentColor' : 'none'} />
        </button>
      </Link>

      <div className={styles.body}>
        <Link href={`/properties/${property.slug}`} className={styles.title}>
          {property.name}
        </Link>

        <div className={styles.location}>
          <MapPin size={14} />
          <span>
            {[property.district, property.province].filter(Boolean).join(', ')}
          </span>
        </div>

        <div className={styles.priceRow}>
          <span className={styles.price}>{formatPrice(property.price, currency, locale, exchangeRates.rates)}</span>
          <span className={styles.unitPrice}>
            {formatPrice(property.price_per_unit, currency, locale, exchangeRates.rates)}/{unit}
          </span>
        </div>

        <div className={styles.specs}>
          <span title={dict.bedrooms}>
            <BedDouble size={15} /> {property.bedrooms}
          </span>
          <span title={dict.bathrooms}>
            <Bath size={15} /> {property.bathrooms}
          </span>
          <span title={dict.parking}>
            <Car size={15} /> {property.parking_spaces}
          </span>
          <span title={dict.propertySize}>
            <Maximize2 size={14} /> {property.property_size} {unit}
          </span>
        </div>

        {footerActions ? <div className={styles.actions}>{footerActions}</div> : null}
      </div>
    </article>
  );
}
