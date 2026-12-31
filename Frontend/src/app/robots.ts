import type { MetadataRoute } from 'next';

export default function robots(): MetadataRoute.Robots {
  const baseUrl = (process.env.NEXT_PUBLIC_SITE_URL || 'http://localhost:3000').replace(/\/$/, '');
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
