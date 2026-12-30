import { ImageResponse } from 'next/og';
import fs from 'node:fs';
import path from 'node:path';
import { fetchPropertyBySlugOrId } from '@/lib/api-server';

export const runtime = 'nodejs';
export const alt = 'BF-property Listing Share Card';
export const size = { width: 1200, height: 630 };
export const contentType = 'image/png';

function loadFont(filename: string): Buffer | null {
  try {
    return fs.readFileSync(path.join(process.cwd(), 'public', 'fonts', 'line-seed', filename));
  } catch {
    return null;
  }
}

function formatThb(amount: number): string {
  return `฿${Math.round(amount).toLocaleString('en-US')}`;
}

export default async function Image({
  params,
}: {
  params: Promise<{ slug: string }>;
}) {
  const { slug } = await params;
  const property = await fetchPropertyBySlugOrId(slug);
  const boldFont = loadFont('LINESeedSansTH-Bold.ttf');
  const regFont = loadFont('LINESeedSansTH-Regular.ttf');

  const fonts: Array<{
    name: string;
    data: Buffer;
    weight: 400 | 700;
    style: 'normal';
  }> = [];
  if (regFont) fonts.push({ name: 'LINESeed', data: regFont, weight: 400, style: 'normal' });
  if (boldFont) fonts.push({ name: 'LINESeed', data: boldFont, weight: 700, style: 'normal' });

  const title = property?.name || 'BF-property Real Estate Marketplace';
  const location = property
    ? [property.district, property.province].filter(Boolean).join(', ')
    : 'Thailand';
  const intent = property?.listing_intent === 'rent' ? 'FOR RENT' : 'FOR SALE';
  const priceText = property
    ? `${formatThb(property.price)}${property.listing_intent === 'rent' ? ' / mo' : ''}`
    : 'Browse Verified Homes & Condos';
  const specs = property
    ? `${property.bedrooms} Bed  ·  ${property.bathrooms} Bath  ·  ${property.property_size} ${property.property_type === 3 ? 'sq.m' : 'sq.wah'}`
    : 'Real-Time Chat  ·  Market Price Benchmark  ·  360° Tour';

  return new ImageResponse(
    (
      <div
        style={{
          width: '100%',
          height: '100%',
          display: 'flex',
          flexDirection: 'column',
          justifyContent: 'space-between',
          background: 'linear-gradient(135deg, #0b1f44 0%, #14428a 58%, #0d9488 100%)',
          color: '#ffffff',
          padding: '54px 64px',
          fontFamily: 'LINESeed, sans-serif',
        }}
      >
        <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center' }}>
          <div style={{ display: 'flex', alignItems: 'center', gap: 16 }}>
            <div
              style={{
                width: 54,
                height: 54,
                borderRadius: 14,
                background: '#f59e0b',
                color: '#0b1f44',
                display: 'flex',
                alignItems: 'center',
                justifyContent: 'center',
                fontSize: 28,
                fontWeight: 700,
              }}
            >
              BF
            </div>
            <div style={{ display: 'flex', flexDirection: 'column' }}>
              <span style={{ fontSize: 30, fontWeight: 700, letterSpacing: '-0.5px' }}>
                BF-property
              </span>
              <span style={{ fontSize: 16, color: '#cbd5e1' }}>
                Smart Real Estate Platform
              </span>
            </div>
          </div>

          <div style={{ display: 'flex', gap: 12 }}>
            <div
              style={{
                background: property?.listing_intent === 'rent' ? '#0d9488' : '#2563eb',
                color: '#ffffff',
                padding: '10px 22px',
                borderRadius: 999,
                fontSize: 19,
                fontWeight: 700,
              }}
            >
              {intent}
            </div>
            {property?.is_featured ? (
              <div
                style={{
                  background: '#f59e0b',
                  color: '#0b1f44',
                  padding: '10px 22px',
                  borderRadius: 999,
                  fontSize: 19,
                  fontWeight: 700,
                }}
              >
                FEATURED
              </div>
            ) : null}
            {property?.is_verified ? (
              <div
                style={{
                  background: '#10b981',
                  color: '#ffffff',
                  padding: '10px 22px',
                  borderRadius: 999,
                  fontSize: 19,
                  fontWeight: 700,
                }}
              >
                VERIFIED
              </div>
            ) : null}
          </div>
        </div>

        <div style={{ display: 'flex', flexDirection: 'column', gap: 16, maxWidth: 1000 }}>
          <div style={{ fontSize: 24, color: '#99f6e4', fontWeight: 700 }}>{location}</div>
          <div
            style={{
              fontSize: 54,
              fontWeight: 700,
              lineHeight: 1.15,
              overflow: 'hidden',
            }}
          >
            {title.length > 52 ? `${title.slice(0, 50)}…` : title}
          </div>
          <div style={{ fontSize: 24, color: '#e2e8f0' }}>{specs}</div>
        </div>

        <div
          style={{
            display: 'flex',
            justifyContent: 'space-between',
            alignItems: 'flex-end',
            borderTop: '2px solid rgba(255,255,255,0.2)',
            paddingTop: 28,
          }}
        >
          <div style={{ display: 'flex', flexDirection: 'column' }}>
            <span style={{ fontSize: 18, color: '#cbd5e1' }}>Listing Price</span>
            <span style={{ fontSize: 48, fontWeight: 700, color: '#fbbf24' }}>{priceText}</span>
          </div>
          <div style={{ fontSize: 22, color: '#e2e8f0' }}>
            {property ? `Agent: ${property.owner_name}` : 'bf-property.local'}
          </div>
        </div>
      </div>
    ),
    {
      ...size,
      fonts,
    }
  );
}
