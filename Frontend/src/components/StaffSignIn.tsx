'use client';

import React, { useEffect, useRef, useState } from 'react';
import Link from 'next/link';
import { useRouter } from 'next/navigation';
import { authPost, ClientApiError } from '@/lib/api-client';
import type { ApiResponse, UserProfile } from '@/lib/types';
import { useApp } from './AppShell';

/** The page BF-HRM sends staff back to, with a ticket behind the # */
export function StaffSignIn() {
  const router = useRouter();
  const { dict, setUser } = useApp();
  const [error, setError] = useState('');
  const started = useRef(false);

  useEffect(() => {
    if (started.current) return;
    started.current = true;
    const back = new URLSearchParams(window.location.hash.slice(1));
    window.history.replaceState(null, '', window.location.pathname);
    authPost<ApiResponse<{ user: UserProfile }>>('hrm', { ticket: back.get('ticket') ?? '', state: back.get('state') ?? '' })
      .then((res) => {
        setUser(res.data.user);
        router.replace('/admin');
        router.refresh();
      })
      .catch((err) => {
        const status = err instanceof ClientApiError ? err.status : 0;
        if (status === 401) setError(dict.staffSignInExpired);
        else if (status === 409) setError(dict.staffSignInTaken);
        else setError(dict.staffSignInDown);
      });
  }, [dict, router, setUser]);

  return (
    <div className="card" style={{ padding: '2rem', maxWidth: 440, width: '100%', display: 'flex', flexDirection: 'column', gap: '1rem' }}>
      {error ? (
        <>
          <div className="alert alert-error" role="alert">{error}</div>
          {/* A plain link: the address answers with a redirect to another site */}
          <a href="/api/auth/hrm" className="btn btn-primary btn-block">{dict.staffSignIn}</a>
          <Link href="/auth/signin" className="btn btn-secondary btn-block">{dict.navSignIn}</Link>
        </>
      ) : (
        <p style={{ margin: 0 }}>{dict.staffSigningIn}</p>
      )}
    </div>
  );
}
