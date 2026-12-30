import { redirect } from 'next/navigation';
import {
  fetchCrmCalendar,
  fetchCrmLeads,
  fetchCurrentUser,
  fetchMyProperties,
  getPreferences,
} from '@/lib/api-server';
import { getDictionary } from '@/lib/i18n';
import { CrmClient } from '@/components/CrmClient';

export const dynamic = 'force-dynamic';

export default async function CrmPage() {
  const user = await fetchCurrentUser();
  if (!user) {
    redirect('/auth/signin');
  }

  const [{ locale }, leads, calendar, myProps] = await Promise.all([
    getPreferences(),
    fetchCrmLeads(),
    fetchCrmCalendar(),
    fetchMyProperties({ limit: '50' }),
  ]);
  const dict = getDictionary(locale);

  return (
    <div className="container" style={{ paddingBottom: '3rem' }}>
      <div className="page-header">
        <h1 className="page-title">{dict.crmTitle}</h1>
        <p className="page-subtitle">{dict.crmSubtitle}</p>
      </div>
      <CrmClient
        initialLeads={leads}
        initialCalendar={calendar}
        myProperties={myProps.data}
      />
    </div>
  );
}
