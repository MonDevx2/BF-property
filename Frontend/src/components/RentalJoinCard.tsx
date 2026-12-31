'use client';

import React, { useEffect, useState } from 'react';
import { useRouter } from 'next/navigation';
import Link from 'next/link';
import type { ApiResponse, Rental } from '@/lib/types';
import { apiProxy, ClientApiError } from '@/lib/api-client';
import { fill, formatBaht, formatDay } from '@/lib/hotel';
import { takeFromHash } from '@/lib/mail-link';
import { useApp } from './AppShell';
import styles from './Hotel.module.css';

const KEEP = 'bf_rental_invite';

type Preview = Pick<Rental, 'room' | 'owner_name' | 'tenant_name' | 'rent' | 'starts_on'>;

/** The landlord's link. The code waits in this tab while a new tenant signs up. */
export function RentalJoinCard() {
  const { dict, locale, user } = useApp();
  const router = useRouter();
  const [code, setCode] = useState<string | null>(null);
  const [preview, setPreview] = useState<Preview | null>(null);
  const [error, setError] = useState('');
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    const fromLink = takeFromHash('code');
    if (fromLink) sessionStorage.setItem(KEEP, fromLink);
    setCode(fromLink ?? sessionStorage.getItem(KEEP) ?? '');
  }, []);

  const signedIn = user !== null;
  useEffect(() => {
    if (code === null) return;
    if (!code) {
      setError(dict.rentalJoinBad);
      return;
    }
    if (!signedIn) return;
    apiProxy<ApiResponse<Preview>>('rentals/invitations/look', { method: 'POST', body: JSON.stringify({ code }) })
      .then((res) => setPreview(res.data))
      .catch(() => setError(dict.rentalJoinBad));
  }, [code, signedIn, dict.rentalJoinBad]);

  const join = async () => {
    setBusy(true);
    try {
      const res = await apiProxy<ApiResponse<Rental>>('rentals/invitations/accept', {
        method: 'POST',
        body: JSON.stringify({ code }),
      });
      sessionStorage.removeItem(KEEP);
      router.push(`/rentals/${res.data.id}`);
    } catch (err) {
      setError(err instanceof ClientApiError && err.status === 400 ? dict.rentalJoinOwn : dict.rentalJoinBad);
      setBusy(false);
    }
  };

  return (
    <div className={`card ${styles.panel}`} style={{ maxWidth: 440, width: '100%', padding: '1.75rem' }}>
      <h1 style={{ margin: 0, fontSize: '1.45rem' }}>{dict.rentalJoinTitle}</h1>
      {error ? (
        <div className="alert alert-error" role="alert">
          {error}
        </div>
      ) : code && !signedIn ? (
        <>
          <p style={{ margin: 0 }}>{dict.rentalJoinSignIn}</p>
          <Link href="/auth/signin?next=/rentals/join" className="btn btn-primary btn-block">
            {dict.navSignIn}
          </Link>
          <Link href="/auth/signup?next=/rentals/join" className="btn btn-secondary btn-block">
            {dict.navSignUp}
          </Link>
        </>
      ) : preview ? (
        <>
          <p style={{ margin: 0 }}>{fill(dict.rentalJoinText, { owner: preview.owner_name })}</p>
          <dl className={styles.lines}>
            <div>
              <dt>{dict.rentalRoom}</dt>
              <dd>{preview.room}</dd>
            </div>
            <div>
              <dt>{dict.rentalTenant}</dt>
              <dd>{preview.tenant_name}</dd>
            </div>
            <div>
              <dt>{dict.rentalLineRent}</dt>
              <dd>{fill(dict.rentalPerMonth, { rent: formatBaht(preview.rent, locale) })}</dd>
            </div>
            <div>
              <dt>{dict.rentalStarts}</dt>
              <dd>{formatDay(preview.starts_on, locale)}</dd>
            </div>
          </dl>
          <button type="button" className="btn btn-primary btn-block" disabled={busy} onClick={() => void join()}>
            {dict.rentalJoinButton}
          </button>
        </>
      ) : (
        <p style={{ margin: 0 }}>{dict.loading}</p>
      )}
    </div>
  );
}
