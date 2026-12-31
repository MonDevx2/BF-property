import { notFound, redirect } from 'next/navigation';
import { fetchCurrentUser, fetchRental, getPreferences } from '@/lib/api-server';
import { getDictionary } from '@/lib/i18n';
import { RentalForm } from '@/components/RentalForm';

export const dynamic = 'force-dynamic';

export default async function EditRentalPage({ params }: { params: Promise<{ id: string }> }) {
  const { id } = await params;
  const [user, { locale }] = await Promise.all([fetchCurrentUser(), getPreferences()]);
  if (!user) redirect(`/auth/signin?next=${encodeURIComponent(`/rentals/${id}/edit`)}`);
  const detail = await fetchRental(id);
  if (!detail?.rental.is_owner || detail.rental.ended_on) notFound();
  const dict = getDictionary(locale);
  return (
    <div className="container" style={{ paddingBottom: '2.5rem' }}>
      <div className="page-header">
        <h1 className="page-title">{dict.rentalFormEdit}</h1>
        <p className="page-subtitle">{dict.rentalFormHow}</p>
      </div>
      <RentalForm rental={detail.rental} />
    </div>
  );
}
