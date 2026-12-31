import { redirect } from 'next/navigation';
import {
  fetchAdminOverview,
  fetchCurrentUser,
  fetchSystemStatus,
  getPreferences,
} from '@/lib/api-server';
import { getDictionary } from '@/lib/i18n';
import { isStaff } from '@/lib/roles';
import { AdminClient } from '@/components/AdminClient';

export const dynamic = 'force-dynamic';

export default async function AdminPage() {
  const [user, { locale }] = await Promise.all([fetchCurrentUser(), getPreferences()]);
  if (!user || !isStaff(user)) redirect('/');
  const [overview, sysStatus] = await Promise.all([
    fetchAdminOverview(),
    fetchSystemStatus(),
  ]);
  const dict = getDictionary(locale);

  return (
    <div className="container" style={{ paddingBottom: '3rem' }}>
      <div className="page-header">
        <h1 className="page-title">{dict.adminPanel}</h1>
      </div>
      <AdminClient
        initialOverview={
          overview ?? {
            total_users: 0,
            verified_users: 0,
            total_properties: 0,
            sale_properties: 0,
            rent_properties: 0,
            verified_properties: 0,
            open_reports: 0,
            total_inquiries: 0,
            pending_appointments: 0,
            pending_reviews: 0,
            pending_applications: 0,
            pending_boosts: 0,
          }
        }
        initialStatus={sysStatus}
        hrmConnected={Boolean(process.env.HRM_WEB_URL)}
      />
    </div>
  );
}
