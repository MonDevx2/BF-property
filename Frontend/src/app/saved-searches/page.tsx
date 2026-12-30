import { redirect } from 'next/navigation';
import { fetchCurrentUser, fetchSavedSearches, getPreferences } from '@/lib/api-server';
import { getDictionary } from '@/lib/i18n';
import { SavedSearchesClient } from '@/components/SavedSearchesClient';

export const dynamic = 'force-dynamic';

export default async function SavedSearchesPage() {
  const [user, { locale }] = await Promise.all([fetchCurrentUser(), getPreferences()]);
  if (!user) redirect('/auth/signin');
  const items = await fetchSavedSearches();
  const dict = getDictionary(locale);

  return (
    <div className="container" style={{ paddingBottom: '3rem' }}>
      <div className="page-header">
        <h1 className="page-title">{dict.savedSearchesTitle}</h1>
      </div>
      <SavedSearchesClient initialItems={items} />
    </div>
  );
}
