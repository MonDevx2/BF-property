import { redirect } from 'next/navigation';
import { fetchCurrentUser, fetchMyRoleApplication, getPreferences } from '@/lib/api-server';
import { getDictionary } from '@/lib/i18n';
import { ProfileView } from '@/components/ProfileClient';
import { RoleApplicationCard } from '@/components/RoleApplicationCard';

export const dynamic = 'force-dynamic';

export default async function ProfilePage() {
  const [user, { locale }] = await Promise.all([fetchCurrentUser(), getPreferences()]);
  if (!user) redirect('/auth/signin');
  const application = await fetchMyRoleApplication();
  const dict = getDictionary(locale);

  return (
    <div className="container" style={{ paddingBottom: '2.5rem' }}>
      <div className="page-header">
        <h1 className="page-title">{dict.navProfile}</h1>
      </div>
      <ProfileView initialUser={user} />
      <RoleApplicationCard user={user} initialApplication={application} />
    </div>
  );
}
