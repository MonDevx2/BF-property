'use client';

import React, { useEffect, useState } from 'react';
import Link from 'next/link';
import { useRouter } from 'next/navigation';
import dynamic from 'next/dynamic';
import {
  BadgeCheck,
  Bath,
  BedDouble,
  Building,
  Calendar,
  Car,
  ChevronLeft,
  ChevronRight,
  ExternalLink,
  Eye,
  FileText,
  Flag,
  GitCompareArrows,
  Heart,
  Home,
  Layers,
  MapPin,
  Maximize2,
  MessageCircle,
  RefreshCw,
  Share2,
  Sparkles,
  TrendingDown,
  Users,
} from 'lucide-react';
import type {
  ApiResponse,
  BankInterestRate,
  MarketStatsResponse,
  PriceHistoryPoint,
  Property,
  SocialShareChannel,
} from '@/lib/types';
import { useApp } from './AppShell';
import { formatPrice, formatRatePill } from '@/lib/currency';
import {
  getFamilySizeLabel,
  getPropertyTypeLabel,
  getRentSuffix,
  getSizeUnit,
  getStatusMeta,
  resolveImageUrl,
} from '@/lib/property-helpers';
import { buildPropertyShareCaption } from '@/lib/social-share';
import { apiProxy } from '@/lib/api-client';
import { ContactOwnerForm } from './ContactOwnerForm';
import { LoanCalculator } from './LoanCalculator';
import { MarketBenchmarkCard } from './MarketBenchmarkCard';
import { PriceHistoryChart } from './PriceHistoryChart';
import { PropertyCard } from './PropertyCard';
import { RecentlyViewedShelf, recordRecentlyViewed } from './RecentlyViewedShelf';
import { SocialShareModal } from './SocialShareModal';
import { VirtualTourViewer } from './VirtualTourViewer';
import styles from './PropertyDetail.module.css';

const LeafletMap = dynamic(() => import('./LeafletMap'), { ssr: false });

export function PropertyDetailClient({
  property,
  initialMarketStats = null,
  initialBankRates = [],
  initialPriceHistory = [],
  similarProperties = [],
}: {
  property: Property;
  initialMarketStats?: MarketStatsResponse | null;
  initialBankRates?: BankInterestRate[];
  initialPriceHistory?: PriceHistoryPoint[];
  similarProperties?: Property[];
}) {
  const router = useRouter();
  const {
    user,
    locale,
    currency,
    exchangeRates,
    ratesLoading,
    refreshExchangeRates,
    dict,
    toast,
    compareItems,
    toggleCompare,
  } = useApp();
  const [favorite, setFavorite] = useState(property.is_favorite);
  const [tab, setTab] = useState<'outside' | 'inside'>('outside');
  const [index, setIndex] = useState(0);
  const [reportOpen, setReportOpen] = useState(false);
  const [reportReason, setReportReason] = useState('wrong_price');
  const [reportDetails, setReportDetails] = useState('');
  const [reporting, setReporting] = useState(false);
  const [startingChat, setStartingChat] = useState(false);
  const [shareOpen, setShareOpen] = useState(false);
  const [shareCount, setShareCount] = useState(property.share_count ?? 0);

  useEffect(() => {
    recordRecentlyViewed(property);
  }, [property]);

  const handleStartChat = async () => {
    if (!user) {
      router.push('/auth/signin');
      return;
    }
    if (user.id === property.owner_id) {
      router.push('/chat');
      return;
    }
    setStartingChat(true);
    try {
      const res = await apiProxy<{ data: { id: string } }>('chat/rooms', {
        method: 'POST',
        body: JSON.stringify({ property_id: property.id }),
      });
      if (res?.data?.id) {
        router.push(`/chat?room=${encodeURIComponent(res.data.id)}`);
      } else {
        toast(dict.chatStartError, 'error');
      }
    } catch {
      toast(dict.chatStartError, 'error');
    } finally {
      setStartingChat(false);
    }
  };

  const outside = property.outside_images?.length
    ? property.outside_images.map((i) => resolveImageUrl(i.original))
    : [resolveImageUrl(property.first_image)];
  const inside = property.inside_images?.length
    ? property.inside_images.map((i) => resolveImageUrl(i.original))
    : outside;
  const activeImages = tab === 'outside' ? outside : inside;
  const activeIdx = index % activeImages.length;
  const currentImg = activeImages[activeIdx];

  const intent = property.listing_intent === 'rent' ? 'rent' : 'sale';
  const statusMeta = getStatusMeta(property.status, locale, intent);
  const typeLabel = getPropertyTypeLabel(property.property_type, locale);
  const unit = getSizeUnit(property.property_type, locale);
  const rentSuffix = intent === 'rent' ? getRentSuffix(locale) : '';
  const hasPriceDrop = Boolean(property.last_price && property.last_price > property.price);
  const isComparing = compareItems.some((c) => c.id === property.id);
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

  const handleRecordShare = async (channel: SocialShareChannel) => {
    try {
      const res = await apiProxy<ApiResponse<{ share_count: number }>>(
        `properties/${property.id}/share`,
        {
          method: 'POST',
          body: JSON.stringify({ channel }),
        }
      );
      if (typeof res?.data?.share_count === 'number') {
        setShareCount(res.data.share_count);
      } else {
        setShareCount((prev) => prev + 1);
      }
    } catch {
      // Share analytics are best-effort; never block user sharing
    }
  };

  const handleReportSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    setReporting(true);
    try {
      await apiProxy(`properties/${property.id}/report`, {
        method: 'POST',
        body: JSON.stringify({
          reason: reportReason,
          details: reportDetails.trim(),
        }),
      });
      setReportOpen(false);
      setReportDetails('');
      toast(dict.reportSuccess, 'success');
    } catch {
      toast(dict.contactError, 'error');
    } finally {
      setReporting(false);
    }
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
      {property.review_status === 'pending' || property.review_status === 'rejected' ? (
        <div className={`alert ${property.review_status === 'rejected' ? 'alert-error' : 'alert-info'}`} style={{ marginBottom: '1rem' }} data-testid="review-banner">
          <strong>{property.review_status === 'pending' ? dict.reviewPending : dict.reviewRejected}</strong>{' '}
          {user?.id !== property.owner_id
            ? dict.reviewStaffHint
            : property.review_status === 'pending'
              ? dict.reviewPendingHint
              : property.review_note}
          {user?.id === property.owner_id && property.review_status === 'rejected' ? (
            <div style={{ marginTop: 6 }}>
              <Link href={`/listings/${property.id}/edit`} className="btn btn-primary btn-sm">{dict.reviewFixAndResend}</Link>
            </div>
          ) : null}
        </div>
      ) : null}

      <div className={styles.topBar}>
        <div className={styles.badges}>
          <span className={`badge badge-${statusMeta.variant}`}>{statusMeta.label}</span>
          <span className="badge badge-type">{typeLabel}</span>
          {property.is_featured ? (
            <span
              className="badge"
              style={{
                background: 'linear-gradient(135deg, #f59e0b, #d97706)',
                color: '#fff',
                display: 'inline-flex',
                alignItems: 'center',
                gap: 4,
              }}
            >
              <Sparkles size={13} /> {dict.featuredBadge}
            </span>
          ) : null}
          {property.is_verified ? (
            <span className="badge" style={{ background: '#059669', color: '#fff', display: 'inline-flex', alignItems: 'center', gap: 4 }}>
              <BadgeCheck size={13} /> {dict.verifiedBadge}
            </span>
          ) : null}
          {hasPriceDrop ? (
            <span className="badge" style={{ background: '#dc2626', color: '#fff', display: 'inline-flex', alignItems: 'center', gap: 4 }}>
              <TrendingDown size={13} /> {dict.priceDropped}
            </span>
          ) : null}
          <span className={styles.views}>
            <Eye size={14} /> {property.view_count} {dict.views}
          </span>
          <span className={styles.views} data-testid="property-share-count">
            <Share2 size={13} /> {shareCount} {dict.sharesCountLabel}
          </span>
        </div>
        <div className={styles.topActions}>
          <button
            type="button"
            className={`btn btn-sm ${isComparing ? 'btn-primary' : 'btn-secondary'}`}
            onClick={() => toggleCompare(property)}
          >
            <GitCompareArrows size={15} />
            <span>{isComparing ? dict.comparing : dict.compare}</span>
          </button>
          <button type="button" className="btn btn-secondary btn-sm" onClick={toggleFavorite}>
            <Heart size={15} fill={favorite ? '#f43f5e' : 'none'} color={favorite ? '#f43f5e' : 'currentColor'} />
            <span>{favorite ? dict.removeFromFavorite : dict.addToFavorite}</span>
          </button>
          <button type="button" className="btn btn-secondary btn-sm" onClick={() => setShareOpen(true)}>
            <Share2 size={15} />
            <span>{dict.share}</span>
          </button>
          <Link
            href={`/properties/${encodeURIComponent(property.slug)}/brochure`}
            className="btn btn-secondary btn-sm"
            data-testid="brochure-link-btn"
          >
            <FileText size={15} />
            <span>{dict.brochureButton}</span>
          </Link>
          <button type="button" className="btn btn-ghost btn-sm" onClick={() => setReportOpen(true)}>
            <Flag size={15} />
            <span>{dict.reportListing}</span>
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
              onClick={() => { setTab('outside'); setIndex(0); }}
            >
              {dict.outsidePhotos} ({outside.length})
            </button>
            <button
              type="button"
              className={`${styles.tabBtn} ${tab === 'inside' ? styles.tabActive : ''}`}
              onClick={() => { setTab('inside'); setIndex(0); }}
            >
              {dict.insidePhotos} ({inside.length})
            </button>
          </div>
          <span className={styles.photoCounter}>{activeIdx + 1} / {activeImages.length}</span>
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
                    {[property.address, property.sub_district, property.district, property.province, property.zip_code]
                      .filter(Boolean)
                      .join(', ')}
                  </span>
                </p>
              </div>
              <div className={styles.priceBox}>
                <strong>
                  {formatPrice(property.price, currency, locale, exchangeRates.rates)}
                  {rentSuffix}
                </strong>
                {hasPriceDrop && property.last_price ? (
                  <span style={{ textDecoration: 'line-through', color: 'var(--text-subtle)' }}>
                    {formatPrice(property.last_price, currency, locale, exchangeRates.rates)}
                    {rentSuffix}
                  </span>
                ) : (
                  <span>
                    {formatPrice(property.price_per_unit, currency, locale, exchangeRates.rates)} / {unit}
                  </span>
                )}
                {intent === 'rent' && (property.rent_deposit || property.min_lease_months) ? (
                  <span style={{ fontSize: '0.8rem', color: 'var(--text-muted)' }}>
                    {property.rent_deposit
                      ? `${dict.rentDeposit}: ${formatPrice(property.rent_deposit, currency, locale, exchangeRates.rates)}`
                      : ''}
                    {property.rent_deposit && property.min_lease_months ? ' · ' : ''}
                    {property.min_lease_months ? `${dict.minLeaseMonths}: ${property.min_lease_months}` : ''}
                  </span>
                ) : null}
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
              <div className={styles.specTile}><BedDouble size={18} /><span>{dict.bedrooms}</span><strong>{property.bedrooms}</strong></div>
              <div className={styles.specTile}><Bath size={18} /><span>{dict.bathrooms}</span><strong>{property.bathrooms}</strong></div>
              <div className={styles.specTile}><Car size={18} /><span>{dict.parking}</span><strong>{property.parking_spaces}</strong></div>
              <div className={styles.specTile}><Maximize2 size={18} /><span>{dict.propertySize}</span><strong>{property.property_size} {unit}</strong></div>
              <div className={styles.specTile}><Layers size={18} /><span>{dict.floors}</span><strong>{property.floors}</strong></div>
              <div className={styles.specTile}><Users size={18} /><span>{dict.familySize}</span><strong>{getFamilySizeLabel(property.family_size, locale)}</strong></div>
              {property.year_built ? (
                <div className={styles.specTile}><Calendar size={18} /><span>{dict.yearBuilt}</span><strong>{property.year_built}</strong></div>
              ) : null}
              {property.project_name ? (
                <div className={styles.specTile}>
                  <Building size={18} />
                  <span>{dict.projectName}</span>
                  <strong>{property.project_name}{property.building ? ` (${property.building})` : ''}</strong>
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
                {property.furniture.length ? property.furniture.map((f) => <span key={f} className="chip">{f}</span>) : <span className={styles.muted}>-</span>}
              </div>
            </div>
            <div className={styles.amenityGroup}>
              <h4>{dict.centralServices}</h4>
              <div className={styles.chipWrap}>
                {property.central_services.length ? property.central_services.map((c) => <span key={c} className="chip">{c}</span>) : <span className={styles.muted}>-</span>}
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
              <a href={gmapsUrl} target="_blank" rel="noopener noreferrer" className="btn btn-secondary btn-sm">
                <ExternalLink size={14} />
                <span>{dict.openGoogleMaps}</span>
              </a>
            </div>
            {property.landmark ? (
              <p className={styles.muted}><strong>{dict.landmark}:</strong> {property.landmark}</p>
            ) : null}
            <LeafletMap latitude={property.latitude} longitude={property.longitude} height={340} />
          </section>

          <VirtualTourViewer
            title={property.name}
            images={[...outside, ...inside]}
            virtualTourUrl={property.virtual_tour_url}
            videoTourUrl={property.video_tour_url}
          />

          <MarketBenchmarkCard
            propertySlug={property.slug}
            propertyType={property.property_type}
            initialStats={initialMarketStats}
          />

          <PriceHistoryChart points={initialPriceHistory} />

          {intent === 'sale' ? (
            <LoanCalculator defaultPrice={property.price} initialBankRates={initialBankRates} />
          ) : null}
        </div>

        <aside className={styles.sideCol}>
          <div className={styles.sticky}>
            <div className={`card ${styles.ownerCard}`} style={{ gap: '0.65rem' }}>
              <span className={styles.muted}>{dict.contactOwnerTitle}</span>
              <Link
                href={`/agents/${property.owner_id}`}
                style={{ fontWeight: 700, fontSize: '1.05rem', color: 'var(--primary)', textDecoration: 'none' }}
              >
                {property.owner_name}
              </Link>
              <span className={styles.muted}>{property.contact_email}</span>
              <button
                type="button"
                className="btn btn-primary"
                style={{ width: '100%', marginTop: '0.25rem' }}
                disabled={startingChat}
                onClick={() => void handleStartChat()}
              >
                <MessageCircle size={16} />
                <span>
                  {user?.id === property.owner_id ? dict.navChat : dict.chatWithSeller}
                </span>
              </button>
              <Link
                href={`/agents/${property.owner_id}`}
                className="btn btn-secondary btn-sm"
                style={{ width: '100%' }}
              >
                <Users size={14} /> {dict.agentsTitle}
              </Link>
            </div>
            <ContactOwnerForm propertyId={property.id} />
          </div>
        </aside>
      </div>

      {similarProperties.length > 0 ? (
        <section style={{ marginTop: '2.25rem', display: 'flex', flexDirection: 'column', gap: '0.9rem' }}>
          <h2 style={{ margin: 0, fontSize: '1.35rem' }}>{dict.similarPropertiesTitle}</h2>
          <div className="property-grid">
            {similarProperties.map((item) => (
              <PropertyCard key={item.id} property={item} />
            ))}
          </div>
        </section>
      ) : null}

      <div style={{ marginTop: '2rem', marginBottom: '1.5rem' }}>
        <RecentlyViewedShelf excludeId={property.id} compact />
      </div>

      {shareOpen ? (
        <SocialShareModal
          open={shareOpen}
          onClose={() => setShareOpen(false)}
          title={dict.shareSocialTitle}
          shareTitle={property.name}
          shareUrl={
            typeof window !== 'undefined'
              ? window.location.href
              : `/properties/${encodeURIComponent(property.slug)}`
          }
          ogImageUrl={`/properties/${encodeURIComponent(property.slug)}/opengraph-image`}
          downloadFilename={`bf-property-${property.slug}.png`}
          {...buildPropertyShareCaption(property, {
            formattedPrice: `${formatPrice(property.price, currency, locale, exchangeRates.rates)}${rentSuffix}`,
            url:
              typeof window !== 'undefined'
                ? window.location.href
                : `https://bf-property.local/properties/${encodeURIComponent(property.slug)}`,
            locale,
          })}
          onChannelAction={(channel) => void handleRecordShare(channel)}
        />
      ) : null}

      {reportOpen ? (
        <div className="modal-backdrop">
          <form className="modal-card" onSubmit={handleReportSubmit} style={{ display: 'flex', flexDirection: 'column', gap: '0.85rem' }}>
            <h3 style={{ margin: 0 }}>{dict.reportListing}</h3>
            <label className="field">
              <span className="field-label">{dict.reportReason}</span>
              <select className="select" value={reportReason} onChange={(e) => setReportReason(e.target.value)}>
                <option value="wrong_price">Wrong price / ราคาไม่ตรง</option>
                <option value="sold_already">Already sold/rented / ขายหรือเช่าแล้ว</option>
                <option value="fraud">Suspected scam / ต้องสงสัย</option>
                <option value="spam">Spam / โฆษณาซ้ำ</option>
                <option value="inappropriate">Inappropriate content / เนื้อหาไม่เหมาะสม</option>
                <option value="other">Other / อื่นๆ</option>
              </select>
            </label>
            <label className="field">
              <span className="field-label">{dict.reportDetails}</span>
              <textarea className="textarea" value={reportDetails} onChange={(e) => setReportDetails(e.target.value)} />
            </label>
            <div style={{ display: 'flex', justifyContent: 'flex-end', gap: '0.5rem' }}>
              <button type="button" className="btn btn-secondary btn-sm" onClick={() => setReportOpen(false)}>
                {dict.cancel}
              </button>
              <button type="submit" className="btn btn-danger btn-sm" disabled={reporting}>
                {reporting ? dict.loading : dict.reportSubmit}
              </button>
            </div>
          </form>
        </div>
      ) : null}
    </div>
  );
}
