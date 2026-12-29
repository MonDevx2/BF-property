import { redirect } from 'next/navigation';
import { fetchCurrentUser, fetchFavorites, getPreferences } from '@/lib/api-server';
import { getDictionary } from '@/lib/i18n';
import { FavoritesClient } from '@/components/FavoritesClient';

export const dynamic = 'force-dynamic';

export default async function FavoritesPage() {
  const [user, { locale }] = await Promise.all([fetchCurrentUser(), getPreferences()]);
  if (!user) redirect('/auth/signin');
  const results = await fetchFavorites({ limit: '50' });
  const dict = getDictionary(locale);

  return (
    <div className="container" style={{ paddingBottom: '2.5rem' }}>
      <div className="page-header">
        <h1 className="page-title">{dict.navFavorites}</h1>
        <p className="page-subtitle">
          {dict.resultsFound} <strong>{results.meta.total}</strong> {dict.resultsUnit}
        </p>
      </div>
      <FavoritesClient initialItems={results.data} />
    </div>
  );
}
