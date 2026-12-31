import { notFound, redirect } from 'next/navigation';
import { fetchCurrentUser, fetchHotelBooking } from '@/lib/api-server';
import { HotelBookingClient } from '@/components/HotelBookingClient';

export const dynamic = 'force-dynamic';

export default async function HotelBookingPage({ params }: { params: Promise<{ id: string }> }) {
  const { id } = await params;
  const user = await fetchCurrentUser();
  if (!user) redirect(`/auth/signin?next=${encodeURIComponent(`/hotel-bookings/${id}`)}`);
  const booking = await fetchHotelBooking(id);
  if (!booking) notFound();
  return <HotelBookingClient initial={booking} />;
}
