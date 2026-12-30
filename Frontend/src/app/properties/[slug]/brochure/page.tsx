import { notFound } from 'next/navigation';
import {
  fetchBankRates,
  fetchPropertyBySlugOrId,
  getPreferences,
} from '@/lib/api-server';
import { getDictionary } from '@/lib/i18n';
import {
  getPropertyTypeLabel,
  getRentSuffix,
  getSizeUnit,
  resolveImageUrl,
} from '@/lib/property-helpers';
import { encodeQrMatrix, buildQrSvgPath } from '@/lib/qr-svg';
import { BrochurePrintBar } from '@/components/BrochurePrintBar';

export const dynamic = 'force-dynamic';

export default async function PropertyBrochurePage({
  params,
}: {
  params: Promise<{ slug: string }>;
}) {
  const { slug } = await params;
  const [property, bankRates, prefs] = await Promise.all([
    fetchPropertyBySlugOrId(slug),
    fetchBankRates(),
    getPreferences(),
  ]);
  if (!property) notFound();

  const dict = getDictionary(prefs.locale);
  const intent = property.listing_intent === 'rent' ? 'rent' : 'sale';
  const typeLabel = getPropertyTypeLabel(property.property_type, prefs.locale);
  const unit = getSizeUnit(property.property_type, prefs.locale);
  const rentSuffix = intent === 'rent' ? getRentSuffix(prefs.locale) : '';

  const siteOrigin = (process.env.NEXT_PUBLIC_SITE_URL || 'http://localhost:3000').replace(/\/$/, '');
  const shareUrl = `${siteOrigin}/properties/${encodeURIComponent(property.slug)}`;
  const qr = buildQrSvgPath(encodeQrMatrix(shareUrl), 2);

  const heroImg = resolveImageUrl(
    property.first_image || property.outside_images?.[0]?.original
  );
  const secondaryImg = resolveImageUrl(
    property.inside_images?.[0]?.original || property.outside_images?.[1]?.original || heroImg
  );
  const topBanks = [...bankRates]
    .sort((a, b) => a.promo_rate_3y - b.promo_rate_3y)
    .slice(0, 3);

  return (
    <div style={{ background: '#f1f5f9', minHeight: '100vh', paddingBottom: '2rem' }}>
      <BrochurePrintBar slug={property.slug} />

      <article
        className="brochure-sheet"
        style={{
          width: '100%',
          maxWidth: '210mm',
          margin: '0 auto',
          background: '#ffffff',
          color: '#0f172a',
          padding: '14mm 14mm 12mm',
          boxShadow: '0 8px 30px rgba(15,23,42,0.12)',
          borderRadius: '10px',
          display: 'flex',
          flexDirection: 'column',
          gap: '14px',
        }}
      >
        <header
          style={{
            display: 'flex',
            justifyContent: 'space-between',
            alignItems: 'flex-start',
            borderBottom: '3px solid #14428a',
            paddingBottom: '10px',
            gap: '12px',
          }}
        >
          <div>
            <div style={{ fontSize: '11px', fontWeight: 700, letterSpacing: '1.2px', color: '#14428a', textTransform: 'uppercase' }}>
              BF-property · {dict.brochureTitle}
            </div>
            <h1 style={{ margin: '4px 0 4px', fontSize: '22px', lineHeight: 1.2 }}>{property.name}</h1>
            <div style={{ fontSize: '12px', color: '#475569' }}>
              {[property.address, property.sub_district, property.district, property.province, property.zip_code]
                .filter(Boolean)
                .join(', ')}
            </div>
          </div>
          <div style={{ textAlign: 'right', flexShrink: 0 }}>
            <div
              style={{
                display: 'inline-block',
                padding: '3px 10px',
                borderRadius: '999px',
                background: intent === 'rent' ? '#0f766e' : '#14428a',
                color: '#fff',
                fontSize: '11px',
                fontWeight: 700,
                marginBottom: '4px',
              }}
            >
              {intent === 'rent' ? dict.intentRent : dict.intentSale} · {typeLabel}
            </div>
            <div style={{ fontSize: '21px', fontWeight: 800, color: '#0f172a' }}>
              ฿{property.price.toLocaleString('en-US')}
              {rentSuffix}
            </div>
            <div style={{ fontSize: '11px', color: '#64748b' }}>
              ฿{Math.round(property.price_per_unit).toLocaleString('en-US')} / {unit}
            </div>
          </div>
        </header>

        <div style={{ display: 'grid', gridTemplateColumns: '1.65fr 1fr', gap: '10px' }}>
          <img
            src={heroImg}
            alt={property.name}
            style={{ width: '100%', height: '240px', objectFit: 'cover', borderRadius: '8px' }}
          />
          <img
            src={secondaryImg}
            alt={property.name}
            style={{ width: '100%', height: '240px', objectFit: 'cover', borderRadius: '8px' }}
          />
        </div>

        <section
          style={{
            display: 'grid',
            gridTemplateColumns: 'repeat(5, 1fr)',
            gap: '8px',
            background: '#f8fafc',
            border: '1px solid #e2e8f0',
            borderRadius: '8px',
            padding: '10px',
            textAlign: 'center',
          }}
        >
          <div>
            <div style={{ fontSize: '10px', color: '#64748b' }}>{dict.bedrooms}</div>
            <div style={{ fontSize: '16px', fontWeight: 800 }}>{property.bedrooms}</div>
          </div>
          <div>
            <div style={{ fontSize: '10px', color: '#64748b' }}>{dict.bathrooms}</div>
            <div style={{ fontSize: '16px', fontWeight: 800 }}>{property.bathrooms}</div>
          </div>
          <div>
            <div style={{ fontSize: '10px', color: '#64748b' }}>{dict.parking}</div>
            <div style={{ fontSize: '16px', fontWeight: 800 }}>{property.parking_spaces}</div>
          </div>
          <div>
            <div style={{ fontSize: '10px', color: '#64748b' }}>{dict.propertySize}</div>
            <div style={{ fontSize: '16px', fontWeight: 800 }}>
              {property.property_size} {unit}
            </div>
          </div>
          <div>
            <div style={{ fontSize: '10px', color: '#64748b' }}>{dict.floors}</div>
            <div style={{ fontSize: '16px', fontWeight: 800 }}>{property.floors}</div>
          </div>
        </section>

        <section style={{ fontSize: '12px', lineHeight: 1.55, color: '#334155' }}>
          <h2 style={{ margin: '0 0 4px', fontSize: '13px', color: '#14428a' }}>{dict.description}</h2>
          <p style={{ margin: 0 }}>{property.detail || '-'}</p>
        </section>

        {property.furniture.length > 0 || property.central_services.length > 0 ? (
          <section style={{ display: 'grid', gridTemplateColumns: '1fr 1fr', gap: '12px', fontSize: '11px' }}>
            <div>
              <h3 style={{ margin: '0 0 4px', fontSize: '12px', color: '#0f172a' }}>{dict.furniture}</h3>
              <div style={{ color: '#475569' }}>{property.furniture.join(' · ') || '-'}</div>
            </div>
            <div>
              <h3 style={{ margin: '0 0 4px', fontSize: '12px', color: '#0f172a' }}>{dict.centralServices}</h3>
              <div style={{ color: '#475569' }}>{property.central_services.join(' · ') || '-'}</div>
            </div>
          </section>
        ) : null}

        {intent === 'sale' && topBanks.length > 0 ? (
          <section
            style={{
              border: '1px solid #e2e8f0',
              borderRadius: '8px',
              padding: '10px 12px',
              background: '#f8fafc',
            }}
          >
            <h2 style={{ margin: '0 0 6px', fontSize: '12px', color: '#14428a' }}>{dict.brochureTopBanks}</h2>
            <div style={{ display: 'grid', gridTemplateColumns: 'repeat(3, 1fr)', gap: '8px', fontSize: '11px' }}>
              {topBanks.map((bank) => (
                <div key={bank.id} style={{ background: '#fff', border: '1px solid #e2e8f0', borderRadius: '6px', padding: '6px 8px' }}>
                  <div style={{ fontWeight: 700, color: bank.brand_color }}>{bank.code}</div>
                  <div>{prefs.locale === 'th' ? bank.name_th : bank.name_en}</div>
                  <div style={{ fontWeight: 800, marginTop: '2px' }}>3Y: {bank.promo_rate_3y.toFixed(2)}% · Eff: {bank.effective_rate.toFixed(2)}%</div>
                </div>
              ))}
            </div>
          </section>
        ) : null}

        <footer
          style={{
            marginTop: 'auto',
            borderTop: '2px solid #e2e8f0',
            paddingTop: '10px',
            display: 'flex',
            justifyContent: 'space-between',
            alignItems: 'center',
            gap: '16px',
          }}
        >
          <div style={{ fontSize: '12px', display: 'flex', flexDirection: 'column', gap: '2px' }}>
            <span style={{ fontSize: '10px', textTransform: 'uppercase', color: '#64748b', fontWeight: 700 }}>
              {dict.contactOwnerTitle}
            </span>
            <strong style={{ fontSize: '15px', color: '#14428a' }}>{property.owner_name}</strong>
            <span>{property.contact_email}</span>
            {property.landmark ? <span style={{ color: '#475569' }}>{dict.landmark}: {property.landmark}</span> : null}
            <span style={{ fontSize: '10px', color: '#94a3b8', marginTop: '4px' }}>{shareUrl}</span>
          </div>
          <div style={{ textAlign: 'center', flexShrink: 0 }} data-testid="brochure-qr">
            <svg
              width="98"
              height="98"
              viewBox={`0 0 ${qr.viewSize} ${qr.viewSize}`}
              xmlns="http://www.w3.org/2000/svg"
              role="img"
              aria-label={dict.brochureScanQr}
              style={{ display: 'block', border: '1px solid #cbd5e1', borderRadius: '6px', background: '#fff' }}
            >
              <rect width={qr.viewSize} height={qr.viewSize} fill="#ffffff" />
              <path d={qr.path} fill="#0f172a" />
            </svg>
            <div style={{ fontSize: '9px', color: '#475569', marginTop: '3px', maxWidth: '110px' }}>
              {dict.brochureScanQr}
            </div>
          </div>
        </footer>
      </article>
    </div>
  );
}
