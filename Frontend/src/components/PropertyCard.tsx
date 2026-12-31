'use client';

import React, { useState } from 'react';
import Link from 'next/link';
import {
  BadgeCheck,
  Bath,
  BedDouble,
  Car,
  GitCompareArrows,
  Heart,
  MapPin,
  Maximize2,
  Share2,
  Sparkles,
  TrendingDown,
} from 'lucide-react';
import type { ApiResponse, Property, SocialShareChannel } from '@/lib/types';
import { useApp } from './AppShell';
import { formatPrice } from '@/lib/currency';
import {
  getPropertyTypeLabel,
  getRentSuffix,
  getSizeUnit,
  getStatusMeta,
  resolveImageUrl,
} from '@/lib/property-helpers';
import { buildPropertyShareCaption } from '@/lib/social-share';
import { apiProxy } from '@/lib/api-client';
import { SocialShareModal } from './SocialShareModal';
import styles from './PropertyCard.module.css';

interface PropertyCardProps {
  property: Property;
  onFavoriteChanged?: (propertyId: string, isFavorite: boolean) => void;
  footerActions?: React.ReactNode;
}

export function PropertyCard({ property, onFavoriteChanged, footerActions }: PropertyCardProps) {
  const { user, locale, currency, exchangeRates, dict, toast, compareItems, toggleCompare } = useApp();
  const [favorite, setFavorite] = useState(property.is_favorite);
  const [busy, setBusy] = useState(false);
  const [shareOpen, setShareOpen] = useState(false);

  const intent = property.listing_intent === 'rent' ? 'rent' : 'sale';
  const statusMeta = getStatusMeta(property.status, locale, intent);
  const typeLabel = getPropertyTypeLabel(property.property_type, locale);
  const unit = getSizeUnit(property.property_type, locale);
  const rentSuffix = intent === 'rent' ? getRentSuffix(locale) : '';
  const hasPriceDrop = Boolean(property.last_price && property.last_price > property.price);
  const isComparing = compareItems.some((c) => c.id === property.id);

  const imageSrc = resolveImageUrl(
    property.first_image ||
      property.outside_images?.[0]?.thumbnail ||
      property.outside_images?.[0]?.original ||
      property.inside_images?.[0]?.thumbnail ||
      property.inside_images?.[0]?.original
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
          {property.review_status === 'pending' || property.review_status === 'rejected' ? (
            <span className="badge" style={{ background: property.review_status === 'pending' ? '#d97706' : '#dc2626', color: '#fff' }}>
              {property.review_status === 'pending' ? dict.reviewPending : dict.reviewRejected}
            </span>
          ) : null}
          {property.is_featured ? (
            <span
              className="badge"
              style={{
                background: 'linear-gradient(135deg, #f59e0b, #d97706)',
                color: '#fff',
                display: 'inline-flex',
                alignItems: 'center',
                gap: 3,
                boxShadow: '0 2px 6px rgba(217,119,6,0.35)',
              }}
            >
              <Sparkles size={11} /> {dict.featuredBadge}
            </span>
          ) : null}
          {property.is_verified ? (
            <span
              className="badge"
              style={{ background: '#059669', color: '#fff', display: 'inline-flex', alignItems: 'center', gap: 3 }}
            >
              <BadgeCheck size={12} /> {dict.verifiedBadge}
            </span>
          ) : null}
          {hasPriceDrop ? (
            <span
              className="badge"
              style={{ background: '#dc2626', color: '#fff', display: 'inline-flex', alignItems: 'center', gap: 3 }}
            >
              <TrendingDown size={12} /> {dict.priceDropped}
            </span>
          ) : null}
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
        <div style={{ display: 'flex', alignItems: 'flex-start', justifyContent: 'space-between', gap: '0.4rem' }}>
          <Link href={`/properties/${property.slug}`} className={styles.title} style={{ flex: 1 }}>
            {property.name}
          </Link>
          <button
            type="button"
            className={`btn btn-sm ${isComparing ? 'btn-primary' : 'btn-ghost'}`}
            style={{ padding: '0.2rem 0.45rem', fontSize: '0.72rem', flexShrink: 0 }}
            onClick={() => toggleCompare(property)}
            title={dict.compare}
            aria-label={isComparing ? dict.comparing : dict.compare}
          >
            <GitCompareArrows size={13} />
          </button>
          <button
            type="button"
            className="btn btn-sm btn-ghost"
            style={{ padding: '0.2rem 0.45rem', fontSize: '0.72rem', flexShrink: 0 }}
            onClick={() => setShareOpen(true)}
            title={dict.shareSocialTitle}
            aria-label={dict.share}
          >
            <Share2 size={13} />
          </button>
        </div>

        <div className={styles.location}>
          <MapPin size={14} />
          <span>
            {[property.district, property.province].filter(Boolean).join(', ')}
          </span>
        </div>

        <div className={styles.priceRow}>
          <span className={styles.price}>
            {formatPrice(property.price, currency, locale, exchangeRates.rates)}
            {rentSuffix}
          </span>
          {hasPriceDrop && property.last_price ? (
            <span style={{ fontSize: '0.75rem', color: 'var(--text-subtle)', textDecoration: 'line-through' }}>
              {formatPrice(property.last_price, currency, locale, exchangeRates.rates)}
            </span>
          ) : (
            <span className={styles.unitPrice}>
              {formatPrice(property.price_per_unit, currency, locale, exchangeRates.rates)}/{unit}
            </span>
          )}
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
      {shareOpen ? (
        <SocialShareModal
          open={shareOpen}
          onClose={() => setShareOpen(false)}
          title={dict.shareSocialTitle}
          shareTitle={property.name}
          shareUrl={
            typeof window !== 'undefined'
              ? `${window.location.origin}/properties/${encodeURIComponent(property.slug)}`
              : `/properties/${encodeURIComponent(property.slug)}`
          }
          ogImageUrl={`/properties/${encodeURIComponent(property.slug)}/opengraph-image`}
          downloadFilename={`bf-property-${property.slug}.png`}
          {...buildPropertyShareCaption(property, {
            formattedPrice: `${formatPrice(property.price, currency, locale, exchangeRates.rates)}${rentSuffix}`,
            url:
              typeof window !== 'undefined'
                ? `${window.location.origin}/properties/${encodeURIComponent(property.slug)}`
                : `https://bf-property.local/properties/${encodeURIComponent(property.slug)}`,
            locale,
          })}
          onChannelAction={(channel: SocialShareChannel) => {
            void apiProxy<ApiResponse<{ share_count: number }>>(`properties/${property.id}/share`, {
              method: 'POST',
              body: JSON.stringify({ channel }),
            }).catch(() => undefined);
          }}
        />
      ) : null}
    </article>
  );
}
