import type { MetadataRoute } from 'next';
import { getSiteUrl } from '@/lib/site-url';

// Without this line, the address would be fixed when the web app is built
export const dynamic = 'force-dynamic';

export default function robots(): MetadataRoute.Robots {
  const baseUrl = getSiteUrl();
  return {
    rules: [
      {
        userAgent: '*',
        allow: '/',
        disallow: ['/admin', '/api/', '/my-properties', '/profile', '/notifications', '/saved-searches', '/inquiries', '/hotel-bookings', '/hotels/book'],
      },
    ],
    sitemap: `${baseUrl}/sitemap.xml`,
  };
}
