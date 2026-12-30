import Link from 'next/link';
import { ArrowRight, Calculator, Search, ShieldCheck } from 'lucide-react';
import { fetchRecommended, getPreferences } from '@/lib/api-server';
import { getDictionary } from '@/lib/i18n';
import { HeroSearch } from '@/components/HeroSearch';
import { PropertyCard } from '@/components/PropertyCard';
import { RecentlyViewedShelf } from '@/components/RecentlyViewedShelf';
import styles from './page.module.css';

export const dynamic = 'force-dynamic';

export default async function HomePage() {
  const [{ locale }, recommended] = await Promise.all([
    getPreferences(),
    fetchRecommended(6),
  ]);
  const dict = getDictionary(locale);

  const types = [
    { type: 1, title: dict.typeSingleHouse, img: '/images/types/singlehouse.jpg' },
    { type: 2, title: dict.typeTownhouse, img: '/images/types/townhouse.jpg' },
    { type: 3, title: dict.typeCondo, img: '/images/types/condo.jpg' },
  ];

  const provinces = [
    { name: 'กรุงเทพมหานคร', label: locale === 'en' ? 'Bangkok' : locale === 'zh' ? '曼谷' : 'กรุงเทพมหานคร', img: '/images/provinces/bangkok.jpg' },
    { name: 'เชียงใหม่', label: locale === 'en' ? 'Chiang Mai' : locale === 'zh' ? '清迈' : 'เชียงใหม่', img: '/images/provinces/chiangmai.jpg' },
    { name: 'ชลบุรี', label: locale === 'en' ? 'Chonburi' : locale === 'zh' ? '春武里' : 'ชลบุรี', img: '/images/provinces/chonburi.jpg' },
    { name: 'ระยอง', label: locale === 'en' ? 'Rayong' : locale === 'zh' ? '罗勇' : 'ระยอง', img: '/images/provinces/rayong.jpg' },
  ];

  return (
    <>
      <section className={styles.hero}>
        <div className={`container ${styles.heroInner}`}>
          <div className={styles.heroCopy}>
            <h1 className={styles.heroTitle}>{dict.heroTitle}</h1>
            <p className={styles.heroSubtitle}>{dict.heroSubtitle}</p>
          </div>
          <HeroSearch />
        </div>
      </section>

      <section className="section">
        <div className="container">
          <div className="section-header">
            <div>
              <h2 className="section-title">{dict.recommendedTitle}</h2>
              <p className="section-subtitle">{dict.recommendedSubtitle}</p>
            </div>
            <Link href="/properties?sort=popular" className="btn btn-secondary btn-sm">
              <span>{dict.seeAll}</span>
              <ArrowRight size={15} />
            </Link>
          </div>

          {recommended.length === 0 ? (
            <div className="empty-state">{dict.emptyProperties}</div>
          ) : (
            <div className="property-grid">
              {recommended.map((p) => (
                <PropertyCard key={p.id} property={p} />
              ))}
            </div>
          )}
        </div>
      </section>

      <RecentlyViewedShelf />

      <section className="section" style={{ background: 'var(--surface-alt)' }}>
        <div className="container">
          <div className="section-header">
            <div>
              <h2 className="section-title">{dict.browseByTypeTitle}</h2>
              <p className="section-subtitle">{dict.browseByTypeSubtitle}</p>
            </div>
          </div>
          <div className={styles.typeGrid}>
            {types.map((t) => (
              <Link
                key={t.type}
                href={`/properties?property_type=${t.type}`}
                className={styles.imageCard}
              >
                <img src={t.img} alt={t.title} />
                <div className={styles.imageOverlay}>
                  <span>{t.title}</span>
                  <span className={styles.imageCta}>
                    {dict.exploreListings} <ArrowRight size={14} />
                  </span>
                </div>
              </Link>
            ))}
          </div>
        </div>
      </section>

      <section className="section">
        <div className="container">
          <div className="section-header">
            <div>
              <h2 className="section-title">{dict.popularProvincesTitle}</h2>
              <p className="section-subtitle">{dict.popularProvincesSubtitle}</p>
            </div>
          </div>
          <div className={styles.provinceGrid}>
            {provinces.map((prov) => (
              <Link
                key={prov.name}
                href={`/properties?province=${encodeURIComponent(prov.name)}`}
                className={styles.imageCard}
              >
                <img src={prov.img} alt={prov.label} />
                <div className={styles.imageOverlay}>
                  <span>{prov.label}</span>
                  <span className={styles.imageCta}>
                    {dict.exploreListings} <ArrowRight size={14} />
                  </span>
                </div>
              </Link>
            ))}
          </div>
        </div>
      </section>

      <section className="section" style={{ background: 'var(--surface-alt)' }}>
        <div className="container">
          <div className="section-header">
            <div>
              <h2 className="section-title">{dict.whyTitle}</h2>
              <p className="section-subtitle">{dict.howItWorksSubtitle}</p>
            </div>
          </div>
          <div className={styles.stepsGrid}>
            <div className={`card ${styles.stepCard}`}>
              <span className={styles.stepNum}><ShieldCheck size={18} /></span>
              <h3>{dict.why1Title}</h3>
              <p>{dict.why1Desc}</p>
            </div>
            <div className={`card ${styles.stepCard}`}>
              <span className={styles.stepNum}><Search size={18} /></span>
              <h3>{dict.why2Title}</h3>
              <p>{dict.why2Desc}</p>
            </div>
            <Link href="/tools/financial" className={`card ${styles.stepCard}`} style={{ textDecoration: 'none', color: 'inherit' }}>
              <span className={styles.stepNum}><Calculator size={18} /></span>
              <h3>{dict.why3Title}</h3>
              <p>{dict.why3Desc}</p>
            </Link>
          </div>
        </div>
      </section>
    </>
  );
}
