import type { Metadata } from 'next';
import { notFound } from 'next/navigation';
import { fetchPropertyBySlugOrId } from '@/lib/api-server';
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
  return {
    title: `${property.name} | BF-property`,
    description: property.detail?.slice(0, 160) || `${property.name} in ${property.province}`,
  };
}

export default async function PropertyDetailPage({
  params,
}: {
  params: Promise<{ slug: string }>;
}) {
  const { slug } = await params;
  const property = await fetchPropertyBySlugOrId(slug);
  if (!property) {
    notFound();
  }
  return <PropertyDetailClient property={property} />;
}
