import { notFound, redirect } from 'next/navigation';
import { fetchCurrentUser, fetchRental } from '@/lib/api-server';
import { RentalClient } from '@/components/RentalClient';

export const dynamic = 'force-dynamic';

export default async function RentalPage({ params }: { params: Promise<{ id: string }> }) {
  const { id } = await params;
  const user = await fetchCurrentUser();
  if (!user) redirect(`/auth/signin?next=${encodeURIComponent(`/rentals/${id}`)}`);
  const detail = await fetchRental(id);
  if (!detail) notFound();
  return <RentalClient initial={detail} />;
}
