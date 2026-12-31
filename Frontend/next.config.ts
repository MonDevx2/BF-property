import type { NextConfig } from 'next';

const isSecureCookie = process.env.COOKIE_SECURE === 'true';

// Read at build time, like every NEXT_PUBLIC_ value the browser code uses
const apiOrigin = new URL(process.env.NEXT_PUBLIC_API_URL || 'http://localhost:8080').origin;
const apiWsOrigin = apiOrigin.replace(/^http/, 'ws');

// Sites that BFhotel's room photos come from, separated by spaces. Also read at build time.
const hotelImageOrigins = (process.env.HOTEL_IMAGE_ORIGINS || 'https://images.unsplash.com')
  .split(/\s+/)
  .filter((o) => /^https:\/\/[\w.*-]+(:\d+)?$/.test(o))
  .join(' ');

const securityHeaders = [
  { key: 'X-Frame-Options', value: 'DENY' },
  { key: 'X-Content-Type-Options', value: 'nosniff' },
  { key: 'Referrer-Policy', value: 'strict-origin-when-cross-origin' },
  { key: 'Permissions-Policy', value: 'camera=(), microphone=(), geolocation=(self), payment=()' },
  { key: 'Cross-Origin-Opener-Policy', value: 'same-origin' },
  {
    key: 'Content-Security-Policy',
    value:
      `default-src 'self'; script-src 'self' 'unsafe-inline'; style-src 'self' 'unsafe-inline'; img-src 'self' data: blob: https://tile.openstreetmap.org https://*.tile.openstreetmap.org ${apiOrigin} ${hotelImageOrigins}; font-src 'self' data:; connect-src 'self' ${apiOrigin} ${apiWsOrigin}; frame-src 'self' https://www.youtube-nocookie.com https://www.youtube.com https://player.vimeo.com https://my.matterport.com https://kuula.co; frame-ancestors 'none'; base-uri 'self'; form-action 'self'; object-src 'none'`,
  },
  ...(isSecureCookie
    ? [{ key: 'Strict-Transport-Security', value: 'max-age=31536000; includeSubDomains' }]
    : []),
];

const nextConfig: NextConfig = {
  output: 'standalone',
  poweredByHeader: false,
  images: {
    unoptimized: true,
  },
  async headers() {
    return [
      {
        source: '/(.*)',
        headers: securityHeaders,
      },
    ];
  },
  async redirects() {
    return [
      { source: '/seach-result', destination: '/properties', permanent: true },
      { source: '/signin', destination: '/auth/signin', permanent: true },
      { source: '/resetpassword', destination: '/auth/reset-password', permanent: true },
      { source: '/add-listing', destination: '/listings/new', permanent: true },
      { source: '/my-property', destination: '/my-properties', permanent: true },
      { source: '/my-favorite', destination: '/favorites', permanent: true },
      { source: '/termsandcondition', destination: '/terms', permanent: true },
      { source: '/property-detail/:name', destination: '/properties/:name', permanent: true },
    ];
  },
  async rewrites() {
    const apiInternal = (process.env.API_INTERNAL_URL || 'http://localhost:8080/api/v1')
      .replace(/\/api\/v1\/?$/, '')
      .replace(/\/$/, '');
    return [
      {
        source: '/uploads/:path*',
        destination: `${apiInternal}/uploads/:path*`,
      },
    ];
  },
};

export default nextConfig;
