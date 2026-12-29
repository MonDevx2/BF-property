import type { NextConfig } from 'next';

const nextConfig: NextConfig = {
  output: 'standalone',
  images: {
    unoptimized: true,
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
