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
};

export default nextConfig;
