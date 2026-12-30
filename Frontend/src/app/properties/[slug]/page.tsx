import type { Metadata } from 'next';
import { notFound } from 'next/navigation';
import {
  fetchBankRates,
  fetchMarketStats,
  fetchPriceHistory,
  fetchPropertyBySlugOrId,
  fetchSimilarProperties,
} from '@/lib/api-server';
import { resolveImageUrl, safeJsonLd } from '@/lib/property-helpers';
import { PropertyDetailClient } from '@/components/PropertyDetailClient';

export const dynamic = 'force-dynamic';

export async function generateMetadata({
  params,
}: {
  params: Promise<{ slug: string }>;
}): Promise<Metadata> {
  const { slug } = await params;
  const property = await fetchPropertyBySlugOrId(slug);
  if (!property) {
    return { title: 'Property Not Found | BF-property' };
  }
  const title = `${property.name} | BF-property`;
  const description =
    property.detail?.slice(0, 160) || `${property.name} in ${property.province}`;
  const ogImage = `/properties/${encodeURIComponent(property.slug)}/opengraph-image`;

  return {
    title,
    description,
    openGraph: {
      title,
      description,
      type: 'website',
      images: [{ url: ogImage, width: 1200, height: 630, alt: property.name }],
    },
    twitter: {
      card: 'summary_large_image',
      title,
      description,
      images: [ogImage],
    },
  };
}

export default async function PropertyDetailPage({
  params,
}: {
  params: Promise<{ slug: string }>;
}) {
  const { slug } = await params;
  const [property, marketStats, bankRates, priceHistory, similarProperties] = await Promise.all([
    fetchPropertyBySlugOrId(slug),
    fetchMarketStats(slug),
    fetchBankRates(),
    fetchPriceHistory(slug),
    fetchSimilarProperties(slug, 4),
  ]);
  if (!property) {
    notFound();
  }

  const jsonLd = {
    '@context': 'https://schema.org',
    '@type': 'RealEstateListing',
    name: property.name,
    description: property.detail,
    image: resolveImageUrl(
      property.first_image || property.outside_images?.[0]?.original
    ),
    address: {
      '@type': 'PostalAddress',
      streetAddress: property.address,
      addressLocality: property.district,
      addressRegion: property.province,
      postalCode: property.zip_code,
      addressCountry: 'TH',
    },
    geo: {
      '@type': 'GeoCoordinates',
      latitude: property.latitude,
      longitude: property.longitude,
    },
    offers: {
      '@type': 'Offer',
      price: property.price,
      priceCurrency: 'THB',
      businessFunction:
        property.listing_intent === 'rent'
          ? 'http://purl.org/goodrelations/v1#LeaseOut'
          : 'http://purl.org/goodrelations/v1#Sell',
    },
  };

  return (
    <>
      <script
        type="application/ld+json"
        dangerouslySetInnerHTML={{ __html: safeJsonLd(jsonLd) }}
      />
      <PropertyDetailClient
        property={property}
        initialMarketStats={marketStats}
        initialBankRates={bankRates}
        initialPriceHistory={priceHistory}
        similarProperties={similarProperties}
      />
    </>
  );
}
