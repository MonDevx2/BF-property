import { redirect } from 'next/navigation';
import { fetchCurrentUser, getPreferences } from '@/lib/api-server';
import { getDictionary } from '@/lib/i18n';
import { ListingWizard } from '@/components/ListingWizard';

export const dynamic = 'force-dynamic';

export default async function NewListingPage() {
  const [user, { locale }] = await Promise.all([fetchCurrentUser(), getPreferences()]);
  if (!user) redirect('/auth/signin');
  const dict = getDictionary(locale);

  return (
    <div className="container" style={{ paddingBottom: '2.5rem' }}>
      <div className="page-header">
        <h1 className="page-title">{dict.createListingTitle}</h1>
      </div>
      <ListingWizard />
    </div>
  );
}
