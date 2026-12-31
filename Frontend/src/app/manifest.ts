import type { MetadataRoute } from 'next';

// An iPhone shows push alerts only for sites that were added to the home screen with a manifest
export default function manifest(): MetadataRoute.Manifest {
  return {
    name: 'BF-property',
    short_name: 'BF-property',
    start_url: '/',
    display: 'standalone',
    background_color: '#ffffff',
    theme_color: '#14428a',
    icons: [{ src: '/images/icons/logo192.png', sizes: '192x192', type: 'image/png' }],
  };
}
