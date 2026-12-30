import { redirect } from 'next/navigation';
import { fetchChatRooms, fetchCurrentUser, getPreferences } from '@/lib/api-server';
import { getDictionary } from '@/lib/i18n';
import { ChatClient } from '@/components/ChatClient';

export const dynamic = 'force-dynamic';

export default async function ChatPage({
  searchParams,
}: {
  searchParams: Promise<{ room?: string }>;
}) {
  const [user, { locale }, params] = await Promise.all([
    fetchCurrentUser(),
    getPreferences(),
    searchParams,
  ]);
  if (!user) {
    redirect('/auth/signin');
  }
  const initialRooms = await fetchChatRooms();
  const dict = getDictionary(locale);

  return (
    <div className="container" style={{ paddingBottom: '2rem' }}>
      <div className="page-header" style={{ marginBottom: '0.75rem' }}>
        <h1 className="page-title">{dict.chatTitle}</h1>
      </div>
      <ChatClient initialRooms={initialRooms} initialRoomId={params.room} />
    </div>
  );
}
