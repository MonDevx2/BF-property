'use client';

import React, { useState } from 'react';
import Link from 'next/link';
import { useRouter } from 'next/navigation';
import type { ApiResponse, HotelBooking, HotelOffer, UserProfile } from '@/lib/types';
import { apiProxy, ClientApiError } from '@/lib/api-client';
import { fill, formatBaht, formatDay, roomName, stayQuery, type Stay } from '@/lib/hotel';
import { useApp } from './AppShell';
import styles from './Hotel.module.css';

/** `bookingId` belongs to this form, so that sending it again after a lost answer never books twice. */
export function HotelBookForm({
  bookingId,
  offer,
  stay,
  user,
  children,
}: {
  bookingId: string;
  offer: HotelOffer;
  stay: Stay;
  user: UserProfile;
  children: React.ReactNode;
}) {
  const router = useRouter();
  const { dict, locale } = useApp();
  const [first, ...rest] = user.display_name.trim().split(/\s+/);
  const [guest, setGuest] = useState({
    first_name: first,
    last_name: rest.join(' '),
    email: user.email,
    phone: user.phone ?? '',
    special_requests: '',
  });
  const [error, setError] = useState('');
  const [mustSearch, setMustSearch] = useState(false);
  const [busy, setBusy] = useState(false);

  const submit = async (e: React.FormEvent) => {
    e.preventDefault();
    setBusy(true);
    setError('');
    try {
      const res = await apiProxy<ApiResponse<HotelBooking>>('hotel-bookings', {
        method: 'POST',
        body: JSON.stringify({
          ...guest,
          id: bookingId,
          room_type_id: offer.room_type.id,
          check_in_date: stay.checkIn,
          check_out_date: stay.checkOut,
          adults: stay.adults,
          children: stay.children,
          expected_total: offer.total_amount,
        }),
      });
      // Going back from the booking leads to the rooms, not to a form that is already used
      router.replace(`/hotel-bookings/${res.data.id}`);
    } catch (err) {
      const status = err instanceof ClientApiError ? err.status : 0;
      setMustSearch(status === 409);
      if (status === 409) setError(dict.hotelErrChanged);
      else if (status === 403) setError(dict.hotelErrTooMany);
      else if (status === 400 || status === 422) setError(dict.hotelErrDetails);
      else if (status === 0 || status >= 500) setError(dict.hotelErrNoAnswer);
      else setError(dict.hotelErrGeneric);
      setBusy(false);
    }
  };

  const text = (key: keyof typeof guest, label: string, props: React.InputHTMLAttributes<HTMLInputElement>) => (
    <label className="field">
      <span className="field-label">{label}</span>
      <input
        className="input"
        required
        {...props}
        value={guest[key]}
        onChange={(e) => setGuest({ ...guest, [key]: e.target.value })}
      />
    </label>
  );

  return (
    <form className={styles.columns} onSubmit={submit}>
      <div className={styles.stack}>
        <section className={`card ${styles.panel}`}>
          <div className={styles.pair}>
            {text('first_name', dict.hotelFirstName, { maxLength: 100, autoComplete: 'given-name' })}
            {text('last_name', dict.hotelLastName, { maxLength: 100, autoComplete: 'family-name' })}
          </div>
          {text('email', dict.contactEmail, { type: 'email', maxLength: 150, autoComplete: 'email' })}
          {text('phone', dict.phone, { type: 'tel', minLength: 9, maxLength: 32, autoComplete: 'tel' })}
          <label className="field">
            <span className="field-label">{dict.hotelRequests}</span>
            <textarea
              className="textarea"
              rows={3}
              maxLength={1000}
              placeholder={dict.hotelRequestsHint}
              value={guest.special_requests}
              onChange={(e) => setGuest({ ...guest, special_requests: e.target.value })}
            />
          </label>
        </section>
        {children}
      </div>

      <aside className={`card ${styles.panel}`}>
        <h2 className={styles.panelTitle}>{dict.hotelYourStay}</h2>
        <strong>{roomName(offer.room_type, locale)}</strong>
        <dl className={styles.lines}>
          <div>
            <dt>{dict.hotelCheckIn}</dt>
            <dd>{formatDay(stay.checkIn, locale)}</dd>
          </div>
          <div>
            <dt>{dict.hotelCheckOut}</dt>
            <dd>{formatDay(stay.checkOut, locale)}</dd>
          </div>
          <div>
            <dt>{fill(dict.hotelNights, { n: offer.nights })}</dt>
            <dd>{fill(dict.hotelRoomGuests, { adults: stay.adults, children: stay.children })}</dd>
          </div>
          <div className={styles.strong}>
            <dt>{dict.hotelMoneyTotal}</dt>
            <dd>{formatBaht(offer.total_amount, locale)}</dd>
          </div>
          {offer.deposit_amount > 0 ? (
            <>
              <div>
                <dt>{dict.hotelPayNow}</dt>
                <dd>{formatBaht(offer.deposit_amount, locale)}</dd>
              </div>
              <div>
                <dt>{dict.hotelPayLater}</dt>
                <dd>{formatBaht(offer.total_amount - offer.deposit_amount, locale)}</dd>
              </div>
            </>
          ) : null}
        </dl>
        {error ? (
          <div className="alert alert-error" role="alert">
            {error}
          </div>
        ) : null}
        {mustSearch ? (
          <Link href={`/hotels?${stayQuery(stay)}`} className="btn btn-primary btn-block">
            {dict.hotelSearchAgain}
          </Link>
        ) : (
          <button type="submit" className="btn btn-accent btn-block" disabled={busy}>
            {busy ? dict.loading : dict.hotelConfirmBooking}
          </button>
        )}
        <span className={`${styles.small} ${styles.center}`}>{dict.hotelBookAgree}</span>
      </aside>
    </form>
  );
}
