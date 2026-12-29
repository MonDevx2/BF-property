'use client';

import React, { useState } from 'react';
import Link from 'next/link';
import dynamic from 'next/dynamic';
import {
  Bath,
  BedDouble,
  Building,
  Calendar,
  Car,
  ChevronLeft,
  ChevronRight,
  ExternalLink,
  Eye,
  Heart,
  Home,
  Layers,
  MapPin,
  Maximize2,
  RefreshCw,
  Share2,
  Users,
} from 'lucide-react';
import type { Property } from '@/lib/types';
import { useApp } from './AppShell';
import { formatPrice, formatRatePill } from '@/lib/currency';
import {
  getFamilySizeLabel,
  getPropertyTypeLabel,
  getSizeUnit,
  getStatusMeta,
  resolveImageUrl,
} from '@/lib/property-helpers';
import { apiProxy } from '@/lib/api-client';
import { ContactOwnerForm } from './ContactOwnerForm';
import { LoanCalculator } from './LoanCalculator';
import styles from './PropertyDetail.module.css';

const LeafletMap = dynamic(() => import('./LeafletMap'), { ssr: false });

export function PropertyDetailClient({ property }: { property: Property }) {
  const { user, locale, currency, exchangeRates, ratesLoading, refreshExchangeRates, dict, toast } = useApp();
  const [favorite, setFavorite] = useState(property.is_favorite);
  const [tab, setTab] = useState<'outside' | 'inside'>('outside');
  const [index, setIndex] = useState(0);

  const outside = property.outside_images?.length
    ? property.outside_images.map((i) => resolveImageUrl(i.original))
    : [resolveImageUrl(property.first_image)];
  const inside = property.inside_images?.length
    ? property.inside_images.map((i) => resolveImageUrl(i.original))
    : outside;
  const activeImages = tab === 'outside' ? outside : inside;
  const activeIdx = index % activeImages.length;
  const currentImg = activeImages[activeIdx];

  const statusMeta = getStatusMeta(property.status, locale);
  const typeLabel = getPropertyTypeLabel(property.property_type, locale);
  const unit = getSizeUnit(property.property_type, locale);
  const gmapsUrl = `https://www.google.com/maps/search/?api=1&query=${property.latitude},${property.longitude}`;

  const toggleFavorite = async () => {
    if (!user) {
      toast(dict.signInTitle, 'info');
      return;
    }
    const next = !favorite;
    setFavorite(next);
    try {
      await apiProxy(`favorites/${property.id}`, { method: next ? 'POST' : 'DELETE' });
      toast(next ? dict.addToFavorite : dict.removeFromFavorite, 'success');
    } catch {
      setFavorite(!next);
      toast(dict.contactError, 'error');
    }
  };

  const handleShare = async () => {
    const url = window.location.href;
    if (navigator.share) {
      await navigator.share({ title: property.name, url }).catch(() => undefined);
      return;
    }
    await navigator.clipboard?.writeText(url).catch(() => undefined);
    toast(dict.copiedLink, 'success');
  };

  return (
    <div className="container">
      <nav className={styles.breadcrumb} aria-label="Breadcrumb">
        <Link href="/"><Home size={13} /> {dict.breadcrumbHome}</Link>
        <span>/</span>
        <Link href="/properties">{dict.navProperties}</Link>
        <span>/</span>
        <span className={styles.breadcrumbCurrent}>{property.name}</span>
      </nav>

      <div className={styles.topBar}>
        <div className={styles.badges}>
          <span className={`badge badge-${statusMeta.variant}`}>{statusMeta.label}</span>
          <span className="badge badge-type">{typeLabel}</span>
          <span className={styles.views}>
            <Eye size={14} /> {property.view_count} {dict.views}
          </span>
        </div>
        <div className={styles.topActions}>
          <button
            type="button"
            className="btn btn-secondary btn-sm"
            onClick={toggleFavorite}
          >
            <Heart size={15} fill={favorite ? '#f43f5e' : 'none'} color={favorite ? '#f43f5e' : 'currentColor'} />
            <span>{favorite ? dict.removeFromFavorite : dict.addToFavorite}</span>
          </button>
          <button type="button" className="btn btn-secondary btn-sm" onClick={handleShare}>
            <Share2 size={15} />
            <span>{dict.share}</span>
          </button>
        </div>
      </div>

      <section className={`card ${styles.galleryCard}`}>
        <div className={styles.galleryStage}>
          <img src={currentImg} alt={property.name} className={styles.stageImg} />
          {activeImages.length > 1 ? (
            <>
              <button
                type="button"
                className={`${styles.navArrow} ${styles.prev}`}
                aria-label="Previous image"
                onClick={() => setIndex((i) => (i - 1 + activeImages.length) % activeImages.length)}
              >
                <ChevronLeft size={20} />
              </button>
              <button
                type="button"
                className={`${styles.navArrow} ${styles.next}`}
                aria-label="Next image"
                onClick={() => setIndex((i) => (i + 1) % activeImages.length)}
              >
                <ChevronRight size={20} />
              </button>
            </>
          ) : null}
          <div className={styles.tabs}>
            <button
              type="button"
              className={`${styles.tabBtn} ${tab === 'outside' ? styles.tabActive : ''}`}
              onClick={() => {
                setTab('outside');
                setIndex(0);
              }}
            >
              {dict.outsidePhotos} ({outside.length})
            </button>
            <button
              type="button"
              className={`${styles.tabBtn} ${tab === 'inside' ? styles.tabActive : ''}`}
              onClick={() => {
                setTab('inside');
                setIndex(0);
              }}
            >
              {dict.insidePhotos} ({inside.length})
            </button>
          </div>
          <span className={styles.photoCounter}>
            {activeIdx + 1} / {activeImages.length}
          </span>
        </div>
        <div className={styles.thumbs}>
          {activeImages.map((src, i) => (
            <button
              key={`${src}-${i}`}
              type="button"
              className={`${styles.thumb} ${i === activeIdx ? styles.thumbActive : ''}`}
              onClick={() => setIndex(i)}
            >
              <img src={src} alt={`${property.name} ${i + 1}`} />
            </button>
          ))}
        </div>
      </section>

      <div className={styles.layout}>
        <div className={styles.mainCol}>
          <section className={`card ${styles.block}`}>
            <div className={styles.titleBlock}>
              <div>
                <h1 className={styles.title}>{property.name}</h1>
                <p className={styles.address}>
                  <MapPin size={15} />
                  <span>
                    {[
                      property.address,
                      property.sub_district,
                      property.district,
                      property.province,
                      property.zip_code,
                    ]
                      .filter(Boolean)
                      .join(', ')}
                  </span>
                </p>
              </div>
              <div className={styles.priceBox}>
                <strong>{formatPrice(property.price, currency, locale, exchangeRates.rates)}</strong>
                <span>
                  {formatPrice(property.price_per_unit, currency, locale, exchangeRates.rates)} / {unit}
                </span>
                {currency !== 'THB' ? (
                  <div className={styles.fxRef}>
                    <span>
                      ≈ {formatPrice(property.price, 'THB', locale, exchangeRates.rates)} · {formatRatePill(currency, exchangeRates)}
                    </span>
                    <button
                      type="button"
                      className={styles.fxInlineBtn}
                      aria-label={dict.fxRefresh}
                      disabled={ratesLoading}
                      onClick={() => void refreshExchangeRates(true)}
                    >
                      <RefreshCw size={12} className={ratesLoading ? styles.spin : ''} />
                    </button>
                  </div>
                ) : null}
              </div>
            </div>

            <div className={styles.specGrid}>
              <div className={styles.specTile}>
                <BedDouble size={18} />
                <span>{dict.bedrooms}</span>
                <strong>{property.bedrooms}</strong>
              </div>
              <div className={styles.specTile}>
                <Bath size={18} />
                <span>{dict.bathrooms}</span>
                <strong>{property.bathrooms}</strong>
              </div>
              <div className={styles.specTile}>
                <Car size={18} />
                <span>{dict.parking}</span>
                <strong>{property.parking_spaces}</strong>
              </div>
              <div className={styles.specTile}>
                <Maximize2 size={18} />
                <span>{dict.propertySize}</span>
                <strong>
                  {property.property_size} {unit}
                </strong>
              </div>
              <div className={styles.specTile}>
                <Layers size={18} />
                <span>{dict.floors}</span>
                <strong>{property.floors}</strong>
              </div>
              <div className={styles.specTile}>
                <Users size={18} />
                <span>{dict.familySize}</span>
                <strong>{getFamilySizeLabel(property.family_size, locale)}</strong>
              </div>
              {property.year_built ? (
                <div className={styles.specTile}>
                  <Calendar size={18} />
                  <span>{dict.yearBuilt}</span>
                  <strong>{property.year_built}</strong>
                </div>
              ) : null}
              {property.project_name ? (
                <div className={styles.specTile}>
                  <Building size={18} />
                  <span>{dict.projectName}</span>
                  <strong>
                    {property.project_name}
                    {property.building ? ` (${property.building})` : ''}
                  </strong>
                </div>
              ) : null}
            </div>
          </section>

          <section className={`card ${styles.block}`}>
            <h2>{dict.description}</h2>
            <p className={styles.description}>{property.detail || '-'}</p>
          </section>

          <section className={`card ${styles.block}`}>
            <h2>{dict.amenities}</h2>
            <div className={styles.amenityGroup}>
              <h4>{dict.furniture}</h4>
              <div className={styles.chipWrap}>
                {property.furniture.length ? (
                  property.furniture.map((f) => (
                    <span key={f} className="chip">{f}</span>
                  ))
                ) : (
                  <span className={styles.muted}>-</span>
                )}
              </div>
            </div>
            <div className={styles.amenityGroup}>
              <h4>{dict.centralServices}</h4>
              <div className={styles.chipWrap}>
                {property.central_services.length ? (
                  property.central_services.map((c) => (
                    <span key={c} className="chip">{c}</span>
                  ))
                ) : (
                  <span className={styles.muted}>-</span>
                )}
              </div>
            </div>
          </section>

          {property.nearby_places.length > 0 ? (
            <section className={`card ${styles.block}`}>
              <h2>{dict.nearbyPlaces}</h2>
              <div className={styles.chipWrap}>
                {property.nearby_places.map((n, idx) => (
                  <span key={`${n.name}-${idx}`} className="chip">
                    <MapPin size={13} />
                    {n.name} ({(n.distance_meters / 1000).toFixed(2)} km)
                  </span>
                ))}
              </div>
            </section>
          ) : null}

          <section className={`card ${styles.block}`}>
            <div className={styles.mapHeader}>
              <h2>{dict.location}</h2>
              <a
                href={gmapsUrl}
                target="_blank"
                rel="noopener noreferrer"
                className="btn btn-secondary btn-sm"
              >
                <ExternalLink size={14} />
                <span>{dict.openGoogleMaps}</span>
              </a>
            </div>
            {property.landmark ? (
              <p className={styles.muted}>
                <strong>{dict.landmark}:</strong> {property.landmark}
              </p>
            ) : null}
            <LeafletMap latitude={property.latitude} longitude={property.longitude} height={340} />
          </section>

          <LoanCalculator defaultPrice={property.price} />
        </div>

        <aside className={styles.sideCol}>
          <div className={styles.sticky}>
            <ContactOwnerForm propertyId={property.id} />
            <div className={`card ${styles.ownerCard}`}>
              <span className={styles.muted}>{dict.contactOwnerTitle}</span>
              <strong>{property.owner_name}</strong>
              <span className={styles.muted}>{property.contact_email}</span>
            </div>
          </div>
        </aside>
      </div>
    </div>
  );
}
