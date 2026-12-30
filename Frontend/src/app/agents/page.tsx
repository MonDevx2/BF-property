import Link from 'next/link';
import { BadgeCheck, Building2, Eye, Home, ShieldCheck, TrendingUp } from 'lucide-react';
import { fetchAgents, getPreferences } from '@/lib/api-server';
import { getDictionary } from '@/lib/i18n';
import { resolveImageUrl } from '@/lib/property-helpers';

export const dynamic = 'force-dynamic';

export default async function AgentsDirectoryPage() {
  const [agents, prefs] = await Promise.all([fetchAgents(), getPreferences()]);
  const dict = getDictionary(prefs.locale);

  return (
    <div className="container" style={{ display: 'flex', flexDirection: 'column', gap: '1.5rem', paddingBlock: '1.25rem' }}>
      <header style={{ display: 'flex', flexDirection: 'column', gap: '0.35rem' }}>
        <h1 style={{ margin: 0, fontSize: '1.85rem' }}>{dict.agentsTitle}</h1>
        <p style={{ margin: 0, color: 'var(--text-muted)' }}>{dict.agentsSubtitle}</p>
      </header>

      {agents.length === 0 ? (
        <div className="card" style={{ padding: '2rem', textAlign: 'center', color: 'var(--text-muted)' }}>
          {dict.emptySavedSearches}
        </div>
      ) : (
        <div style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fill, minmax(300px, 1fr))', gap: '1rem' }}>
          {agents.map((a) => (
            <Link
              key={a.id}
              href={`/agents/${a.id}`}
              className="card"
              style={{
                padding: '1.25rem',
                textDecoration: 'none',
                color: 'inherit',
                display: 'flex',
                flexDirection: 'column',
                gap: '0.85rem',
              }}
            >
              <div style={{ display: 'flex', alignItems: 'center', gap: '0.9rem' }}>
                <img
                  src={resolveImageUrl(a.photo_url)}
                  alt={a.display_name}
                  style={{ width: 62, height: 62, borderRadius: '50%', objectFit: 'cover', border: '2px solid var(--border)' }}
                />
                <div style={{ minWidth: 0, flex: 1 }}>
                  <div style={{ display: 'flex', alignItems: 'center', gap: 6, flexWrap: 'wrap' }}>
                    <strong style={{ fontSize: '1.05rem' }}>{a.display_name}</strong>
                    {a.is_verified_agent ? (
                      <span
                        className="badge"
                        style={{ background: '#059669', color: '#fff', fontSize: '0.7rem', display: 'inline-flex', alignItems: 'center', gap: 3 }}
                      >
                        <BadgeCheck size={11} /> {dict.verifiedAgent}
                      </span>
                    ) : null}
                  </div>
                  {a.agency_name ? (
                    <div style={{ fontSize: '0.84rem', color: 'var(--text-muted)', display: 'flex', alignItems: 'center', gap: 4 }}>
                      <Building2 size={13} /> {a.agency_name}
                    </div>
                  ) : null}
                  {a.license_no ? (
                    <div style={{ fontSize: '0.76rem', color: 'var(--text-subtle)', display: 'flex', alignItems: 'center', gap: 4 }}>
                      <ShieldCheck size={12} /> {a.license_no}
                    </div>
                  ) : null}
                </div>
              </div>

              {a.bio ? (
                <p style={{ margin: 0, fontSize: '0.88rem', color: 'var(--text-muted)', lineHeight: 1.45 }}>
                  {a.bio.slice(0, 120)}
                  {a.bio.length > 120 ? '…' : ''}
                </p>
              ) : null}

              <div style={{ display: 'flex', gap: '0.85rem', flexWrap: 'wrap', fontSize: '0.82rem', paddingTop: '0.5rem', borderTop: '1px solid var(--border)' }}>
                <span style={{ display: 'inline-flex', alignItems: 'center', gap: 4 }}>
                  <Home size={13} color="var(--primary)" /> {a.listing_count} {dict.agentListings}
                </span>
                <span style={{ display: 'inline-flex', alignItems: 'center', gap: 4 }}>
                  <Eye size={13} /> {a.total_views.toLocaleString()}
                </span>
                <span style={{ display: 'inline-flex', alignItems: 'center', gap: 4, color: '#0d9488', fontWeight: 600 }}>
                  <TrendingUp size={13} /> {a.response_rate}%
                </span>
              </div>
            </Link>
          ))}
        </div>
      )}
    </div>
  );
}
