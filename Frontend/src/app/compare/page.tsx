import { getPreferences } from '@/lib/api-server';
import { getDictionary } from '@/lib/i18n';
import { CompareClient } from '@/components/CompareClient';

export const dynamic = 'force-dynamic';

export default async function ComparePage() {
  const { locale } = await getPreferences();
  const dict = getDictionary(locale);

  return (
    <div className="container" style={{ paddingBottom: '3rem' }}>
      <div className="page-header">
        <h1 className="page-title">{dict.compareTitle}</h1>
        <p className="page-subtitle">{dict.compareMaxHint}</p>
      </div>
      <CompareClient />
    </div>
  );
}
