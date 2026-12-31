'use client';

import React, { useEffect, useRef, useState } from 'react';
import Link from 'next/link';
import { apiProxy } from '@/lib/api-client';
import { takeFromHash } from '@/lib/mail-link';
import type { ApiResponse, UserProfile } from '@/lib/types';
import { useApp } from './AppShell';

const CARD: React.CSSProperties = {
  padding: '2rem',
  maxWidth: 440,
  width: '100%',
  display: 'flex',
  flexDirection: 'column',
  gap: '1rem',
};

type Step = 'working' | 'done' | 'bad';

/** Opened from the "confirm your email" mail */
export function VerifyEmailCard() {
  const { dict, user, setUser } = useApp();
  const [step, setStep] = useState<Step>('working');
  const started = useRef(false);

  useEffect(() => {
    if (started.current) return;
    started.current = true;
    const token = takeFromHash('token');
    if (!token) {
      setStep('bad');
      return;
    }
    apiProxy('auth/verify-email', { method: 'POST', body: JSON.stringify({ token }) })
      .then(async () => {
        setStep('done');
        if (user) setUser((await apiProxy<ApiResponse<UserProfile>>('users/me')).data);
      })
      .catch(() => setStep((s) => (s === 'done' ? s : 'bad')));
  }, [user, setUser]);

  return (
    <div className="card" style={CARD}>
      <h1 style={{ margin: 0, fontSize: '1.45rem' }}>{dict.verifyEmailTitle}</h1>
      {step === 'working' ? <p style={{ margin: 0 }}>{dict.verifyEmailWorking}</p> : null}
      {step === 'done' ? <div className="alert alert-success">{dict.verifyEmailDone}</div> : null}
      {step === 'bad' ? <div className="alert alert-error">{dict.linkInvalid}</div> : null}
      <Link href={user ? '/profile' : '/'} className="btn btn-secondary btn-block">
        {user ? dict.navProfile : dict.backHome}
      </Link>
    </div>
  );
}

/** Opened from the newsletter mails. It waits for a press, because some mail scanners open links. */
export function NewsletterCard() {
  const { dict } = useApp();
  const [link, setLink] = useState<{ action: 'confirm' | 'leave'; token: string } | null>(null);
  const [step, setStep] = useState<Step | 'ask'>('working');

  useEffect(() => {
    const confirm = takeFromHash('confirm');
    const leave = confirm ? null : takeFromHash('leave');
    if (confirm) setLink({ action: 'confirm', token: confirm });
    else if (leave) setLink({ action: 'leave', token: leave });
    setStep((s) => (s === 'working' ? (confirm || leave ? 'ask' : 'bad') : s));
  }, []);

  const press = async () => {
    if (!link) return;
    setStep('working');
    try {
      await apiProxy(link.action === 'confirm' ? 'subscriptions/confirm' : 'subscriptions/unsubscribe', {
        method: 'POST',
        body: JSON.stringify({ token: link.token }),
      });
      setStep('done');
    } catch {
      setStep('bad');
    }
  };

  const leaving = link?.action === 'leave';
  return (
    <div className="card" style={CARD}>
      <h1 style={{ margin: 0, fontSize: '1.45rem' }}>{dict.newsletterPageTitle}</h1>
      {step === 'ask' ? (
        <>
          <p style={{ margin: 0, color: 'var(--text-muted)' }}>
            {leaving ? dict.newsletterLeaveHint : dict.newsletterConfirmHint}
          </p>
          <button type="button" className="btn btn-primary btn-block" onClick={() => void press()}>
            {leaving ? dict.newsletterLeaveBtn : dict.newsletterConfirmBtn}
          </button>
        </>
      ) : null}
      {step === 'done' ? (
        <div className="alert alert-success">{leaving ? dict.newsletterLeft : dict.newsletterConfirmed}</div>
      ) : null}
      {step === 'bad' ? <div className="alert alert-error">{dict.linkInvalid}</div> : null}
      <Link href="/" className="btn btn-secondary btn-block">
        {dict.backHome}
      </Link>
    </div>
  );
}
