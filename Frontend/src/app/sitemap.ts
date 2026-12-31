import type { MetadataRoute } from 'next';
import { API_INTERNAL_BASE } from '@/lib/api-server';
import { getSiteUrl } from '@/lib/site-url';
import type { ApiResponse } from '@/lib/types';

export const dynamic = 'force-dynamic';

export default async function sitemap(): Promise<MetadataRoute.Sitemap> {
  const baseUrl = getSiteUrl();
  const staticRoutes: MetadataRoute.Sitemap = [
    { url: `${baseUrl}/`, changeFrequency: 'daily', priority: 1.0 },
    { url: `${baseUrl}/properties`, changeFrequency: 'hourly', priority: 0.9 },
    { url: `${baseUrl}/compare`, changeFrequency: 'weekly', priority: 0.6 },
    { url: `${baseUrl}/terms`, changeFrequency: 'monthly', priority: 0.3 },
    { url: `${baseUrl}/privacy`, changeFrequency: 'monthly', priority: 0.3 },
  ];

  try {
    const res = await fetch(`${API_INTERNAL_BASE}/properties/sitemap`, { cache: 'no-store' });
    if (!res.ok) return staticRoutes;
    const json = (await res.json()) as ApiResponse<Array<{ slug: string; updated_at: string }>>;
    const listingRoutes: MetadataRoute.Sitemap = json.data.map((p) => ({
      url: `${baseUrl}/properties/${encodeURIComponent(p.slug)}`,
      lastModified: new Date(p.updated_at),
      changeFrequency: 'weekly',
      priority: 0.8,
    }));
    return [...staticRoutes, ...listingRoutes];
  } catch {
    return staticRoutes;
  }
}
