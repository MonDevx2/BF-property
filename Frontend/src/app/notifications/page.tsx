import { redirect } from 'next/navigation';
import { fetchCurrentUser, fetchNotifications, getPreferences } from '@/lib/api-server';
import { getDictionary } from '@/lib/i18n';
import { NotificationsClient } from '@/components/NotificationsClient';
import { PushToggle } from '@/components/PushToggle';

export const dynamic = 'force-dynamic';

export default async function NotificationsPage() {
  const [user, { locale }] = await Promise.all([fetchCurrentUser(), getPreferences()]);
  if (!user) redirect('/auth/signin');
  const data = await fetchNotifications();
  const dict = getDictionary(locale);

  return (
    <div className="container" style={{ paddingBottom: '3rem', maxWidth: 820 }}>
      <div className="page-header">
        <h1 className="page-title">{dict.notificationsTitle}</h1>
      </div>
      <PushToggle />
      <NotificationsClient initial={data} />
    </div>
  );
}
