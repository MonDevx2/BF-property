import { randomUUID } from 'node:crypto';
import Link from 'next/link';
import { notFound, redirect } from 'next/navigation';
import { fetchCurrentUser, fetchHotelInfo, fetchHotelOffers, fetchSystemStatus, getPreferences } from '@/lib/api-server';
import { getDictionary } from '@/lib/i18n';
import { parseStay, stayQuery } from '@/lib/hotel';
import { HotelBookForm } from '@/components/HotelBookForm';
import { HotelTerms } from '@/components/HotelTerms';

export const dynamic = 'force-dynamic';

export default async function HotelBookPage({ searchParams }: { searchParams: Promise<Record<string, string>> }) {
  const query = await searchParams;
  const stay = parseStay(query);
  if (!stay) redirect('/hotels');
  const [status, user, { locale }, info, offers] = await Promise.all([
    fetchSystemStatus(),
    fetchCurrentUser(),
    getPreferences(),
    fetchHotelInfo(),
    fetchHotelOffers(stay),
  ]);
  if (!info && !status.hotels_enabled) notFound();
  if (!user) {
    const back = `/hotels/book?room=${encodeURIComponent(query.room ?? '')}&${stayQuery(stay)}`;
    redirect(`/auth/signin?next=${encodeURIComponent(back)}`);
  }
  const dict = getDictionary(locale);
  const offer = offers?.find((o) => String(o.room_type.id) === query.room);

  return (
    <div className="container" style={{ paddingBottom: '2.5rem' }}>
      <div className="page-header">
        <h1 className="page-title">{dict.hotelBookTitle}</h1>
      </div>
      {info && offer ? (
        <HotelBookForm bookingId={randomUUID()} offer={offer} stay={stay} user={user}>
          <HotelTerms terms={info.terms} dict={dict} />
        </HotelBookForm>
      ) : (
        <div className="empty-state">
          <p>{info && offers ? dict.hotelErrChanged : dict.hotelDown}</p>
          <Link href={`/hotels?${stayQuery(stay)}`} prefetch={false} className="btn btn-primary">
            {dict.hotelSearchAgain}
          </Link>
        </div>
      )}
    </div>
  );
}
