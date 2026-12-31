import Link from 'next/link';
import { redirect } from 'next/navigation';
import { fetchCurrentUser, fetchHotelBookings, getPreferences } from '@/lib/api-server';
import { getDictionary } from '@/lib/i18n';
import { bookedRoomName, formatBaht, formatDay, hotelStatus } from '@/lib/hotel';
import styles from '@/components/Hotel.module.css';

export const dynamic = 'force-dynamic';

export default async function HotelBookingsPage() {
  const [user, { locale }] = await Promise.all([fetchCurrentUser(), getPreferences()]);
  if (!user) redirect('/auth/signin?next=/hotel-bookings');
  const bookings = await fetchHotelBookings();
  const dict = getDictionary(locale);

  return (
    <div className="container" style={{ paddingBottom: '2.5rem' }}>
      <div className="page-header">
        <h1 className="page-title">{dict.navHotelBookings}</h1>
        <p className="page-subtitle">{dict.hotelBookingsSubtitle}</p>
      </div>
      {bookings.length === 0 ? (
        <div className="empty-state">
          <p>{dict.hotelNoBookings}</p>
          <Link href="/hotels" className="btn btn-primary">
            {dict.hotelSearchButton}
          </Link>
        </div>
      ) : (
        <div className={styles.rooms}>
          {bookings.map((b) => {
            const { label, badge } = hotelStatus(b, dict);
            const r = b.reservation;
            return (
              <article key={b.id} className={`card ${styles.booking}`}>
                <div>
                  <h2>{r ? bookedRoomName(r, locale) : dict.navHotels}</h2>
                  <div className={styles.facts}>
                    <span className={`badge ${badge}`}>{label}</span>
                    <span>
                      {formatDay(b.check_in_date, locale)} – {formatDay(b.check_out_date, locale)}
                    </span>
                    {r ? <span>{formatBaht(r.total_amount, locale)}</span> : null}
                    {r ? <span>{r.confirmation_code}</span> : null}
                  </div>
                </div>
                <Link href={`/hotel-bookings/${b.id}`} className="btn btn-secondary btn-sm">
                  {dict.hotelViewBooking}
                </Link>
              </article>
            );
          })}
        </div>
      )}
    </div>
  );
}
