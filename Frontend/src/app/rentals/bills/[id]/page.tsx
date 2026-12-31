import { notFound, redirect } from 'next/navigation';
import { fetchCurrentUser, fetchRentalBill } from '@/lib/api-server';
import { RentalBillClient } from '@/components/RentalBillClient';

export const dynamic = 'force-dynamic';

export default async function RentalBillPage({ params }: { params: Promise<{ id: string }> }) {
  const { id } = await params;
  const user = await fetchCurrentUser();
  if (!user) redirect(`/auth/signin?next=${encodeURIComponent(`/rentals/bills/${id}`)}`);
  const detail = await fetchRentalBill(id);
  if (!detail) notFound();
  return <RentalBillClient initial={detail} />;
}
