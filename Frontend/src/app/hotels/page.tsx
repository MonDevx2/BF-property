import Link from 'next/link';
import { notFound } from 'next/navigation';
import { Clock, MapPin, Phone } from 'lucide-react';
import { fetchHotelInfo, fetchHotelOffers, fetchSystemStatus, getPreferences } from '@/lib/api-server';
import { getDictionary } from '@/lib/i18n';
import { fill, formatDay, parseStay, stayQuery, todayAtHotel } from '@/lib/hotel';
import { HotelOfferList, HotelRoomList } from '@/components/HotelRooms';
import { HotelSearchForm } from '@/components/HotelSearchForm';
import { HotelTerms } from '@/components/HotelTerms';
import styles from '@/components/Hotel.module.css';

export const dynamic = 'force-dynamic';

export default async function HotelsPage({ searchParams }: { searchParams: Promise<Record<string, string>> }) {
  const stay = parseStay(await searchParams);
  const [status, { locale }, info, offers] = await Promise.all([
    fetchSystemStatus(),
    getPreferences(),
    fetchHotelInfo(),
    stay ? fetchHotelOffers(stay) : null,
  ]);
  if (!info && !status.hotels_enabled) notFound();
  const dict = getDictionary(locale);

  if (!info || (stay && !offers)) {
    return (
      <div className="container" style={{ padding: '2.5rem 1.25rem' }}>
        <div className="empty-state">
          <p>{dict.hotelDown}</p>
          <Link href={stay ? `/hotels?${stayQuery(stay)}` : '/hotels'} prefetch={false} className="btn btn-primary">
            {dict.hotelRetry}
          </Link>
        </div>
      </div>
    );
  }

  const { hotel, terms, room_types: rooms } = info;
  return (
    <div className="container" style={{ paddingBottom: '2.5rem' }}>
      <div className="page-header">
        <h1 className="page-title">{fill(dict.hotelTitle, { name: hotel.name })}</h1>
        <div className={styles.facts}>
          <span>
            <MapPin size={15} /> {hotel.address}
            <a
              href={`https://www.google.com/maps/search/?api=1&query=${hotel.latitude},${hotel.longitude}`}
              target="_blank"
              rel="noopener noreferrer"
            >
              {dict.hotelMap}
            </a>
          </span>
          <span>
            <Clock size={15} />
            {fill(dict.hotelTimes, { in: hotel.check_in_time, out: hotel.check_out_time })}
          </span>
          <a href={`tel:${hotel.phone.replace(/[^\d+]/g, '')}`}>
            <Phone size={15} /> {fill(dict.hotelContactPhone, { phone: hotel.phone })}
          </a>
        </div>
      </div>

      <HotelSearchForm key={stay ? stayQuery(stay) : 'new'} stay={stay} today={todayAtHotel()} />

      {stay && offers ? (
        <>
          <h2 className="section-title">
            {fill(dict.hotelOffersTitle, { from: formatDay(stay.checkIn, locale), to: formatDay(stay.checkOut, locale) })}
          </h2>
          <div style={{ marginTop: '1rem' }}>
            {offers.length > 0 ? (
              <HotelOfferList offers={offers} stay={stay} />
            ) : (
              <div className="empty-state">{dict.hotelNoRooms}</div>
            )}
          </div>
        </>
      ) : (
        <>
          <h2 className="section-title">{dict.hotelRoomsTitle}</h2>
          <p className="section-subtitle" style={{ marginBottom: '1rem' }}>
            {dict.hotelRoomsHint}
          </p>
          <HotelRoomList rooms={rooms} />
        </>
      )}

      <HotelTerms terms={terms} dict={dict} />
    </div>
  );
}
