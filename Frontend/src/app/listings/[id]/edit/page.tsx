import { notFound, redirect } from 'next/navigation';
import { fetchCurrentUser, fetchPropertyBySlugOrId, getPreferences } from '@/lib/api-server';
import { getDictionary } from '@/lib/i18n';
import { ListingWizard } from '@/components/ListingWizard';

export const dynamic = 'force-dynamic';

export default async function EditListingPage({
  params,
}: {
  params: Promise<{ id: string }>;
}) {
  const { id } = await params;
  const [user, { locale }, property] = await Promise.all([
    fetchCurrentUser(),
    getPreferences(),
    fetchPropertyBySlugOrId(id),
  ]);
  if (!user) redirect('/auth/signin');
  if (!property) notFound();
  if (property.owner_id !== user.id) redirect('/my-properties');

  const dict = getDictionary(locale);

  return (
    <div className="container" style={{ paddingBottom: '2.5rem' }}>
      <div className="page-header">
        <h1 className="page-title">{dict.editListingTitle}</h1>
      </div>
      <ListingWizard initialProperty={property} />
    </div>
  );
}
