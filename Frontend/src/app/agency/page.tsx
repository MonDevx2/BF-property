import { redirect } from 'next/navigation';
import {
  fetchAgency,
  fetchAgencyInvitations,
  fetchCurrentUser,
  fetchTeamLeads,
  getPreferences,
} from '@/lib/api-server';
import { getDictionary } from '@/lib/i18n';
import { AgencyClient } from '@/components/AgencyClient';

export const dynamic = 'force-dynamic';

export default async function AgencyPage() {
  const user = await fetchCurrentUser();
  if (!user) redirect('/auth/signin');
  if (user.role !== 'agency_owner' && user.role !== 'agent') redirect('/profile');

  const [{ locale }, agency, invitations, leads] = await Promise.all([
    getPreferences(),
    fetchAgency(),
    fetchAgencyInvitations(),
    user.role === 'agency_owner' ? fetchTeamLeads() : [],
  ]);
  const dict = getDictionary(locale);

  return (
    <div className="container" style={{ paddingBottom: '3rem' }}>
      <div className="page-header">
        <h1 className="page-title">{dict.navAgency}</h1>
        {agency?.is_owner ? <p className="page-subtitle">{dict.agencySubtitle}</p> : null}
      </div>
      <AgencyClient agency={agency} invitations={invitations} leads={leads} />
    </div>
  );
}
