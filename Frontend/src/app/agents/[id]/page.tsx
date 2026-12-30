import type { Metadata } from 'next';
import Link from 'next/link';
import { notFound } from 'next/navigation';
import { ArrowLeft, BadgeCheck, Building2, Eye, ShieldCheck, Sparkles, Star, TrendingUp } from 'lucide-react';
import { fetchAgentProfile, fetchAgentReviews, getPreferences } from '@/lib/api-server';
import { getDictionary } from '@/lib/i18n';
import { resolveImageUrl } from '@/lib/property-helpers';
import { PropertyCard } from '@/components/PropertyCard';
import { AgentShareButton } from '@/components/AgentShareButton';
import { AgentReviewsSection } from '@/components/AgentReviewsSection';

export const dynamic = 'force-dynamic';

export async function generateMetadata({
  params,
}: {
  params: Promise<{ id: string }>;
}): Promise<Metadata> {
  const { id } = await params;
  const profile = await fetchAgentProfile(id);
  if (!profile) return { title: 'Agent Not Found | BF-property' };
  const title = `${profile.agent.display_name} | BF-property`;
  const description =
    profile.agent.bio?.slice(0, 150) ||
    `${profile.agent.agency_name || 'Verified Real Estate Advisor'} · ${profile.stats.total_listings} listings`;
  const ogImage = `/agents/${encodeURIComponent(id)}/opengraph-image`;
  return {
    title,
    description,
    openGraph: {
      title,
      description,
      type: 'profile',
      images: [{ url: ogImage, width: 1200, height: 630, alt: profile.agent.display_name }],
    },
    twitter: {
      card: 'summary_large_image',
      title,
      description,
      images: [ogImage],
    },
  };
}

export default async function AgentProfilePage({
  params,
}: {
  params: Promise<{ id: string }>;
}) {
  const { id } = await params;
  const [profile, reviews, prefs] = await Promise.all([
    fetchAgentProfile(id),
    fetchAgentReviews(id),
    getPreferences(),
  ]);
  if (!profile) notFound();

  const dict = getDictionary(prefs.locale);
  const { agent, stats, properties } = profile;

  return (
    <div className="container" style={{ display: 'flex', flexDirection: 'column', gap: '1.5rem', paddingBlock: '1.25rem' }}>
      <Link href="/agents" className="btn btn-ghost btn-sm" style={{ alignSelf: 'flex-start' }}>
        <ArrowLeft size={16} /> {dict.navAgents}
      </Link>

      <section
        className="card"
        style={{
          padding: '1.5rem',
          display: 'grid',
          gridTemplateColumns: 'auto 1fr auto',
          gap: '1.25rem',
          alignItems: 'center',
        }}
      >
        <img
          src={resolveImageUrl(agent.photo_url)}
          alt={agent.display_name}
          style={{
            width: 96,
            height: 96,
            borderRadius: '50%',
            objectFit: 'cover',
            border: '3px solid var(--primary)',
          }}
        />
        <div style={{ display: 'flex', flexDirection: 'column', gap: '0.45rem' }}>
          <div style={{ display: 'flex', alignItems: 'center', gap: '0.5rem', flexWrap: 'wrap' }}>
            <h1 style={{ margin: 0, fontSize: '1.6rem' }}>{agent.display_name}</h1>
            {agent.is_verified_agent ? (
              <span
                className="badge"
                style={{ background: '#059669', color: '#fff', display: 'inline-flex', alignItems: 'center', gap: 4 }}
              >
                <BadgeCheck size={13} /> {dict.verifiedAgent}
              </span>
            ) : null}
            {(agent.review_count ?? 0) > 0 ? (
              <span
                className="badge"
                style={{ background: '#fef3c7', color: '#92400e', display: 'inline-flex', alignItems: 'center', gap: 4, fontWeight: 700 }}
              >
                <Star size={12} fill="#f59e0b" color="#f59e0b" />
                {(agent.avg_rating ?? 0).toFixed(1)} ({agent.review_count})
              </span>
            ) : null}
          </div>
          <div style={{ display: 'flex', gap: '1rem', flexWrap: 'wrap', fontSize: '0.88rem', color: 'var(--text-muted)' }}>
            {agent.agency_name ? (
              <span style={{ display: 'inline-flex', alignItems: 'center', gap: 4 }}>
                <Building2 size={14} /> {agent.agency_name}
              </span>
            ) : null}
            {agent.license_no ? (
              <span style={{ display: 'inline-flex', alignItems: 'center', gap: 4 }}>
                <ShieldCheck size={14} /> {dict.licenseLabel}: {agent.license_no}
              </span>
            ) : null}
            <span style={{ display: 'inline-flex', alignItems: 'center', gap: 4, color: '#0d9488', fontWeight: 600 }}>
              <TrendingUp size={14} /> {dict.responseRateLabel}: {agent.response_rate}%
            </span>
          </div>
          {agent.bio ? <p style={{ margin: '0.25rem 0 0', lineHeight: 1.5 }}>{agent.bio}</p> : null}
        </div>
        <div style={{ alignSelf: 'flex-start' }}>
          <AgentShareButton agent={agent} />
        </div>
      </section>

      <section style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fit, minmax(160px, 1fr))', gap: '0.85rem' }}>
        <div className="card" style={{ padding: '1rem' }}>
          <div style={{ fontSize: '0.8rem', color: 'var(--text-muted)' }}>{dict.agentListings}</div>
          <div style={{ fontSize: '1.5rem', fontWeight: 700 }}>{stats.total_listings}</div>
        </div>
        <div className="card" style={{ padding: '1rem' }}>
          <div style={{ fontSize: '0.8rem', color: 'var(--text-muted)' }}>{dict.verifiedBadge}</div>
          <div style={{ fontSize: '1.5rem', fontWeight: 700, color: '#059669' }}>{stats.verified_listings}</div>
        </div>
        <div className="card" style={{ padding: '1rem' }}>
          <div style={{ fontSize: '0.8rem', color: 'var(--text-muted)', display: 'inline-flex', alignItems: 'center', gap: 4 }}>
            <Sparkles size={13} color="#d97706" /> {dict.featuredBadge}
          </div>
          <div style={{ fontSize: '1.5rem', fontWeight: 700, color: '#d97706' }}>{stats.featured_listings}</div>
        </div>
        <div className="card" style={{ padding: '1rem' }}>
          <div style={{ fontSize: '0.8rem', color: 'var(--text-muted)', display: 'inline-flex', alignItems: 'center', gap: 4 }}>
            <Eye size={13} /> {dict.totalViews}
          </div>
          <div style={{ fontSize: '1.5rem', fontWeight: 700 }}>{stats.total_views.toLocaleString()}</div>
        </div>
      </section>

      <section style={{ display: 'flex', flexDirection: 'column', gap: '0.9rem' }}>
        <h2 style={{ margin: 0 }}>{dict.agentListings} ({properties.length})</h2>
        <div className="property-grid">
          {properties.map((p) => (
            <PropertyCard key={p.id} property={p} />
          ))}
        </div>
      </section>

      {reviews ? <AgentReviewsSection agentId={id} initialData={reviews} /> : null}
    </div>
  );
}
