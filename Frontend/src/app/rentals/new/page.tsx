import { redirect } from 'next/navigation';
import { fetchCurrentUser, fetchPropertyBySlugOrId, getPreferences } from '@/lib/api-server';
import { getDictionary } from '@/lib/i18n';
import { RentalForm } from '@/components/RentalForm';

export const dynamic = 'force-dynamic';

export default async function NewRentalPage({ searchParams }: { searchParams: Promise<{ property?: string }> }) {
  const [{ property: id }, user, { locale }] = await Promise.all([searchParams, fetchCurrentUser(), getPreferences()]);
  if (!user) redirect(`/auth/signin?next=${encodeURIComponent(id ? `/rentals/new?property=${id}` : '/rentals/new')}`);
  const property = id ? await fetchPropertyBySlugOrId(id) : null;
  const dict = getDictionary(locale);
  return (
    <div className="container" style={{ paddingBottom: '2.5rem' }}>
      <div className="page-header">
        <h1 className="page-title">{dict.rentalAdd}</h1>
      </div>
      <RentalForm
        listing={property ? { id: property.id, name: property.name, price: property.price, status: property.status } : undefined}
      />
    </div>
  );
}
