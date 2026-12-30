import { redirect } from 'next/navigation';
import {
  fetchCurrentUser,
  fetchMyProperties,
  fetchOwnerAnalytics,
  getPreferences,
} from '@/lib/api-server';
import { getDictionary } from '@/lib/i18n';
import { MyPropertiesClient } from '@/components/MyPropertiesClient';

export const dynamic = 'force-dynamic';

export default async function MyPropertiesPage() {
  const [user, { locale }] = await Promise.all([fetchCurrentUser(), getPreferences()]);
  if (!user) redirect('/auth/signin');
  const [results, analytics] = await Promise.all([
    fetchMyProperties({ limit: '50' }),
    fetchOwnerAnalytics(),
  ]);
  const dict = getDictionary(locale);

  return (
    <div className="container" style={{ paddingBottom: '2.5rem' }}>
      <div className="page-header">
        <h1 className="page-title">{dict.navMyProperties}</h1>
        <p className="page-subtitle">
          {dict.resultsFound} <strong>{results.meta.total}</strong> {dict.resultsUnit}
        </p>
      </div>
      <MyPropertiesClient initialItems={results.data} analytics={analytics} />
    </div>
  );
}
