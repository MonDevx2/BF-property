import Link from 'next/link';
import { redirect } from 'next/navigation';
import { Plus } from 'lucide-react';
import { fetchCurrentUser, fetchRentals, getPreferences } from '@/lib/api-server';
import { getDictionary } from '@/lib/i18n';
import { fill, formatBaht, formatDay } from '@/lib/hotel';
import { billStatus } from '@/lib/rentals';
import type { RentalItem } from '@/lib/types';
import hotel from '@/components/Hotel.module.css';
import styles from '@/components/Rental.module.css';

export const dynamic = 'force-dynamic';

export default async function RentalsPage() {
  const [user, { locale }] = await Promise.all([fetchCurrentUser(), getPreferences()]);
  if (!user) redirect('/auth/signin?next=/rentals');
  const { items, this_month: month } = await fetchRentals();
  const dict = getDictionary(locale);
  const letting = items.filter((r) => r.is_owner);
  const renting = items.filter((r) => !r.is_owner);

  const row = (r: RentalItem) => {
    const bill = r.open_bill;
    const state = r.ended_on
      ? { label: dict.rentalEnded, badge: 'badge-private' }
      : bill
        ? billStatus(bill, dict)
        : { label: dict.rentalNothingOpen, badge: 'badge-ready' };
    return (
      <article key={r.id} className={`card ${hotel.booking}`}>
        <div>
          <h2>{r.room}</h2>
          <div className={hotel.facts}>
            <span className={`badge ${state.badge}`}>{state.label}</span>
            {bill ? (
              <span>
                {formatBaht(bill.total, locale)} · {fill(dict.rentalDue, { day: formatDay(bill.due_on, locale) })}
              </span>
            ) : (
              <span>{fill(dict.rentalPerMonth, { rent: formatBaht(r.rent, locale) })}</span>
            )}
            <span>{r.is_owner ? r.tenant_name : r.owner_name}</span>
            {r.open_repairs > 0 ? <span>{fill(dict.rentalOpenRepairs, { n: r.open_repairs })}</span> : null}
            {r.is_owner && !r.tenant_joined && !r.ended_on ? <span>{dict.rentalNotJoined}</span> : null}
          </div>
        </div>
        <Link href={`/rentals/${r.id}`} className="btn btn-secondary btn-sm">
          {dict.rentalOpen}
        </Link>
      </article>
    );
  };

  return (
    <div className="container" style={{ paddingBottom: '2.5rem' }}>
      <div className="page-header" style={{ display: 'flex', flexWrap: 'wrap', justifyContent: 'space-between', gap: '1rem' }}>
        <div>
          <h1 className="page-title">{dict.navRentals}</h1>
          <p className="page-subtitle">{dict.rentalsSubtitle}</p>
        </div>
        <Link href="/rentals/new" className="btn btn-primary" style={{ alignSelf: 'center' }}>
          <Plus size={16} /> {dict.rentalAdd}
        </Link>
      </div>

      {items.length === 0 ? (
        <div className="empty-state">
          <p>{dict.rentalsEmpty}</p>
        </div>
      ) : null}

      {letting.length > 0 ? (
        <section className={styles.group}>
          <dl className={styles.sums}>
            <div className={`card ${styles.sum}`}>
              <dt>{dict.rentalBilled}</dt>
              <dd>{formatBaht(month.billed, locale)}</dd>
            </div>
            <div className={`card ${styles.sum}`}>
              <dt>{dict.rentalReceived}</dt>
              <dd>{formatBaht(month.received, locale)}</dd>
            </div>
            <div className={`card ${styles.sum}`}>
              <dt>{dict.rentalLateSum}</dt>
              <dd className={month.late > 0 ? styles.late : undefined}>{formatBaht(month.late, locale)}</dd>
            </div>
          </dl>
          <h2>{dict.rentalsLetting}</h2>
          <div className={hotel.rooms}>{letting.map(row)}</div>
        </section>
      ) : null}
      {renting.length > 0 ? (
        <section className={styles.group}>
          <h2>{dict.rentalsRenting}</h2>
          <div className={hotel.rooms}>{renting.map(row)}</div>
        </section>
      ) : null}
    </div>
  );
}
