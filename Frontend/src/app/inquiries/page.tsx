import { redirect } from 'next/navigation';
import { fetchCurrentUser, fetchMyInquiries, getPreferences } from '@/lib/api-server';
import { getDictionary } from '@/lib/i18n';
import { InquiriesClient } from '@/components/InquiriesClient';

export const dynamic = 'force-dynamic';

export default async function InquiriesPage() {
  const [user, { locale }] = await Promise.all([fetchCurrentUser(), getPreferences()]);
  if (!user) redirect('/auth/signin');
  const data = await fetchMyInquiries();
  const dict = getDictionary(locale);

  return (
    <div className="container" style={{ paddingBottom: '3rem', maxWidth: 920 }}>
      <div className="page-header">
        <h1 className="page-title">{dict.inquiriesTitle}</h1>
      </div>
      <InquiriesClient initial={data} />
    </div>
  );
}
