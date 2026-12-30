import { ImageResponse } from 'next/og';
import fs from 'node:fs';
import path from 'node:path';
import { fetchAgentProfile } from '@/lib/api-server';

export const runtime = 'nodejs';
export const alt = 'BF-property Verified Agent Certificate Card';
export const size = { width: 1200, height: 630 };
export const contentType = 'image/png';

function loadFont(filename: string): Buffer | null {
  try {
    return fs.readFileSync(path.join(process.cwd(), 'public', 'fonts', 'line-seed', filename));
  } catch {
    return null;
  }
}

export default async function Image({
  params,
}: {
  params: Promise<{ id: string }>;
}) {
  const { id } = await params;
  const profile = await fetchAgentProfile(id);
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

  const agent = profile?.agent;
  const stats = profile?.stats;
  const displayName = agent?.display_name || 'BF-property Agent';
  const agency = agent?.agency_name || 'Independent Real Estate Advisor';
  const licenseNo = agent?.license_no || '—';
  const responseRate = agent?.response_rate ?? 98;
  const totalListings = stats?.total_listings ?? agent?.listing_count ?? 0;
  const verifiedListings = stats?.verified_listings ?? agent?.verified_listings ?? 0;
  const isVerified = Boolean(agent?.is_verified_agent);

  return new ImageResponse(
    (
      <div
        style={{
          width: '100%',
          height: '100%',
          display: 'flex',
          padding: 28,
          background: 'linear-gradient(135deg, #0b1f44 0%, #103b75 55%, #0f766e 100%)',
          fontFamily: 'LINESeed, sans-serif',
        }}
      >
        <div
          style={{
            width: '100%',
            height: '100%',
            display: 'flex',
            flexDirection: 'column',
            justifyContent: 'space-between',
            borderRadius: 24,
            border: '3px solid rgba(245, 158, 11, 0.78)',
            background: 'rgba(11, 31, 68, 0.48)',
            padding: '42px 54px',
            color: '#ffffff',
          }}
        >
          <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center' }}>
            <div style={{ display: 'flex', alignItems: 'center', gap: 16 }}>
              <div
                style={{
                  width: 52,
                  height: 52,
                  borderRadius: 14,
                  background: '#f59e0b',
                  color: '#0b1f44',
                  display: 'flex',
                  alignItems: 'center',
                  justifyContent: 'center',
                  fontSize: 26,
                  fontWeight: 700,
                }}
              >
                BF
              </div>
              <div style={{ display: 'flex', flexDirection: 'column' }}>
                <span style={{ fontSize: 26, fontWeight: 700 }}>BF-property</span>
                <span style={{ fontSize: 15, color: '#fcd34d', letterSpacing: '1.5px' }}>
                  {isVerified ? 'VERIFIED AGENT CERTIFICATE' : 'AGENT PROFILE CARD'}
                </span>
              </div>
            </div>
            <div
              style={{
                display: 'flex',
                alignItems: 'center',
                background: isVerified ? '#059669' : '#2563eb',
                color: '#ffffff',
                padding: '10px 24px',
                borderRadius: 999,
                fontSize: 19,
                fontWeight: 700,
              }}
            >
              {isVerified ? 'VERIFIED AGENT' : 'TRUSTED MEMBER'}
            </div>
          </div>

          <div style={{ display: 'flex', flexDirection: 'column', gap: 12 }}>
            <div style={{ display: 'flex', fontSize: 20, color: '#99f6e4', fontWeight: 700 }}>{agency}</div>
            <div style={{ display: 'flex', fontSize: 58, fontWeight: 700, lineHeight: 1.12 }}>
              {displayName.length > 38 ? `${displayName.slice(0, 36)}…` : displayName}
            </div>
            <div style={{ display: 'flex', fontSize: 23, color: '#e2e8f0' }}>
              {`License No. ${licenseNo}`}
            </div>
          </div>

          <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'flex-end' }}>
            <div style={{ display: 'flex', gap: 40 }}>
              <div style={{ display: 'flex', flexDirection: 'column' }}>
                <span style={{ fontSize: 16, color: '#cbd5e1' }}>Active Listings</span>
                <span style={{ fontSize: 38, fontWeight: 700, color: '#ffffff' }}>{totalListings}</span>
              </div>
              <div style={{ display: 'flex', flexDirection: 'column' }}>
                <span style={{ fontSize: 16, color: '#cbd5e1' }}>Verified Listings</span>
                <span style={{ fontSize: 38, fontWeight: 700, color: '#34d399' }}>{verifiedListings}</span>
              </div>
              <div style={{ display: 'flex', flexDirection: 'column' }}>
                <span style={{ fontSize: 16, color: '#cbd5e1' }}>Response Rate</span>
                <span style={{ fontSize: 38, fontWeight: 700, color: '#fbbf24' }}>{responseRate}%</span>
              </div>
              {agent && (agent.review_count ?? 0) > 0 ? (
                <div style={{ display: 'flex', flexDirection: 'column' }}>
                  <span style={{ fontSize: 16, color: '#cbd5e1' }}>{`Reviews (${agent.review_count})`}</span>
                  <span style={{ fontSize: 38, fontWeight: 700, color: '#fde68a' }}>
                    {`${(agent.avg_rating ?? 0).toFixed(1)} / 5`}
                  </span>
                </div>
              ) : null}
            </div>
            <div style={{ display: 'flex', flexDirection: 'column', alignItems: 'flex-end' }}>
              <span style={{ fontSize: 15, color: '#94a3b8' }}>Official Digital Credential</span>
              <span style={{ fontSize: 18, color: '#e2e8f0', fontWeight: 700 }}>bf-property</span>
            </div>
          </div>
        </div>
      </div>
    ),
    {
      ...size,
      ...(fonts.length ? { fonts } : {}),
    }
  );
}
