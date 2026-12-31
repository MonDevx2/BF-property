'use client';

import React, { useEffect, useState } from 'react';
import Link from 'next/link';
import { useRouter } from 'next/navigation';
import { useApp } from './AppShell';
import { apiProxy, authPost, ClientApiError } from '@/lib/api-client';
import { takeFromHash } from '@/lib/mail-link';
import type { ApiResponse, UserProfile } from '@/lib/types';

function withNext(path: string, next: string): string {
  return next === '/' ? path : `${path}?next=${encodeURIComponent(next)}`;
}

/** `next` is the page that asked the visitor to sign in. */
export function SignInForm({ next = '/', staff = false }: { next?: string; staff?: boolean }) {
  const router = useRouter();
  const { dict, setUser, toast } = useApp();
  const [email, setEmail] = useState('');
  const [password, setPassword] = useState('');
  const [error, setError] = useState('');
  const [loading, setLoading] = useState(false);

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    setError('');
    setLoading(true);
    try {
      const res = await authPost<ApiResponse<{ user: UserProfile }>>('login', {
        email: email.trim(),
        password,
      });
      setUser(res.data.user);
      toast(dict.signInTitle, 'success');
      router.push(next);
      router.refresh();
    } catch (err) {
      // The API gives the end date in English: "suspended until 2027-01-07 10:00 UTC"
      const until = err instanceof Error ? /suspended until ([\d-]+)/.exec(err.message)?.[1] : undefined;
      if (until) setError(`${dict.accountSuspended} (${dict.suspendedUntil} ${until})`);
      else setError(err instanceof Error ? err.message : 'Invalid credentials');
    } finally {
      setLoading(false);
    }
  };

  return (
    <form className="card" style={{ padding: '2rem', maxWidth: 440, width: '100%', display: 'flex', flexDirection: 'column', gap: '1rem' }} onSubmit={handleSubmit}>
      <div>
        <h1 style={{ margin: 0, fontSize: '1.55rem' }}>{dict.signInTitle}</h1>
        <p style={{ margin: '0.3rem 0 0', color: 'var(--text-muted)', fontSize: '0.9rem' }}>
          {dict.signInSubtitle}
        </p>
      </div>

      {error ? <div className="alert alert-error">{error}</div> : null}

      <label className="field">
        <span className="field-label">{dict.contactEmail}</span>
        <input type="email" required className="input" value={email} onChange={(e) => setEmail(e.target.value)} />
      </label>

      <label className="field">
        <span className="field-label">{dict.password}</span>
        <input type="password" required className="input" value={password} onChange={(e) => setPassword(e.target.value)} />
      </label>

      <button type="submit" className="btn btn-primary btn-block" disabled={loading}>
        {loading ? dict.loading : dict.navSignIn}
      </button>

      <div style={{ display: 'flex', justifyContent: 'space-between', fontSize: '0.86rem', color: 'var(--text-muted)' }}>
        <Link href="/auth/reset-password">{dict.resetPasswordTitle}</Link>
        <Link href={withNext('/auth/signup', next)} style={{ color: 'var(--primary)', fontWeight: 600 }}>
          {dict.navSignUp}
        </Link>
      </div>

      <div className="alert alert-info" style={{ fontSize: '0.8rem' }}>
        {dict.demoHint}
      </div>
      {staff ? (
        <a href="/api/auth/hrm" style={{ textAlign: 'center', fontSize: '0.86rem', color: 'var(--text-muted)' }}>
          {dict.staffSignIn}
        </a>
      ) : null}
    </form>
  );
}

export function SignUpForm({ next = '/' }: { next?: string }) {
  const router = useRouter();
  const { dict, setUser, toast } = useApp();
  const [displayName, setDisplayName] = useState('');
  const [email, setEmail] = useState('');
  const [password, setPassword] = useState('');
  const [confirmPassword, setConfirmPassword] = useState('');
  const [error, setError] = useState('');
  const [loading, setLoading] = useState(false);

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    setError('');
    if (password.length < 8) {
      setError('Password must be at least 8 characters');
      return;
    }
    if (password !== confirmPassword) {
      setError('Passwords do not match');
      return;
    }
    setLoading(true);
    try {
      const res = await authPost<ApiResponse<{ user: UserProfile }>>('register', {
        display_name: displayName.trim(),
        email: email.trim(),
        password,
      });
      setUser(res.data.user);
      toast(dict.signUpTitle, 'success');
      router.push(next);
      router.refresh();
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Registration failed');
    } finally {
      setLoading(false);
    }
  };

  return (
    <form className="card" style={{ padding: '2rem', maxWidth: 440, width: '100%', display: 'flex', flexDirection: 'column', gap: '1rem' }} onSubmit={handleSubmit}>
      <div>
        <h1 style={{ margin: 0, fontSize: '1.55rem' }}>{dict.signUpTitle}</h1>
        <p style={{ margin: '0.3rem 0 0', color: 'var(--text-muted)', fontSize: '0.9rem' }}>
          {dict.signUpSubtitle}
        </p>
      </div>

      {error ? <div className="alert alert-error">{error}</div> : null}

      <label className="field">
        <span className="field-label">{dict.displayName}</span>
        <input type="text" required minLength={2} className="input" value={displayName} onChange={(e) => setDisplayName(e.target.value)} />
      </label>

      <label className="field">
        <span className="field-label">{dict.contactEmail}</span>
        <input type="email" required className="input" value={email} onChange={(e) => setEmail(e.target.value)} />
      </label>

      <label className="field">
        <span className="field-label">{dict.password}</span>
        <input type="password" required minLength={8} className="input" value={password} onChange={(e) => setPassword(e.target.value)} />
      </label>

      <label className="field">
        <span className="field-label">{dict.confirmPassword}</span>
        <input type="password" required minLength={8} className="input" value={confirmPassword} onChange={(e) => setConfirmPassword(e.target.value)} />
      </label>

      <button type="submit" className="btn btn-primary btn-block" disabled={loading}>
        {loading ? dict.loading : dict.navSignUp}
      </button>

      <p style={{ margin: 0, textAlign: 'center', fontSize: '0.86rem', color: 'var(--text-muted)' }}>
        <Link href={withNext('/auth/signin', next)} style={{ color: 'var(--primary)', fontWeight: 600 }}>
          {dict.navSignIn}
        </Link>
        {' · '}
        <Link href="/terms">{dict.footerTerms}</Link>
        {' · '}
        <Link href="/privacy">{dict.privacyTitle}</Link>
      </p>
    </form>
  );
}

export function ResetPasswordForm() {
  const { dict } = useApp();
  const [step, setStep] = useState<'request' | 'sent' | 'new' | 'done'>('request');
  const [email, setEmail] = useState('');
  const [token, setToken] = useState('');
  const [newPassword, setNewPassword] = useState('');
  const [error, setError] = useState('');
  const [loading, setLoading] = useState(false);

  // The link in the mail ends with #token=...
  useEffect(() => {
    const fromMail = takeFromHash('token');
    if (!fromMail) return;
    setToken(fromMail);
    setStep('new');
  }, []);

  const handleRequest = async (e: React.FormEvent) => {
    e.preventDefault();
    setLoading(true);
    setError('');
    try {
      const res = await apiProxy<ApiResponse<{ message: string; reset_token?: string }>>(
        'auth/forgot-password',
        {
          method: 'POST',
          body: JSON.stringify({ email: email.trim() }),
        }
      );
      // Only a developer's computer without a mail server answers with the token itself
      setToken(res.data.reset_token ?? '');
      setStep(res.data.reset_token ? 'new' : 'sent');
    } catch (err) {
      setError(err instanceof Error ? err.message : dict.contactError);
    } finally {
      setLoading(false);
    }
  };

  const handleReset = async (e: React.FormEvent) => {
    e.preventDefault();
    setLoading(true);
    setError('');
    try {
      await apiProxy('auth/reset-password', {
        method: 'POST',
        body: JSON.stringify({ token, new_password: newPassword }),
      });
      setStep('done');
    } catch (err) {
      if (err instanceof ClientApiError && err.status === 400) {
        setError(dict.linkInvalid);
        setStep('request');
      } else {
        setError(err instanceof Error ? err.message : dict.contactError);
      }
    } finally {
      setLoading(false);
    }
  };

  return (
    <div className="card" style={{ padding: '2rem', maxWidth: 440, width: '100%', display: 'flex', flexDirection: 'column', gap: '1rem' }}>
      <div>
        <h1 style={{ margin: 0, fontSize: '1.45rem' }}>{dict.resetPasswordTitle}</h1>
        <p style={{ margin: '0.3rem 0 0', color: 'var(--text-muted)', fontSize: '0.9rem' }}>
          {step === 'new' ? dict.resetPasswordNewSubtitle : dict.resetPasswordSubtitle}
        </p>
      </div>

      {error ? <div className="alert alert-error">{error}</div> : null}
      {step === 'sent' ? <div className="alert alert-success">{dict.resetPasswordSent}</div> : null}
      {step === 'done' ? <div className="alert alert-success">{dict.resetPasswordDone}</div> : null}

      {step === 'request' ? (
        <form onSubmit={handleRequest} style={{ display: 'flex', flexDirection: 'column', gap: '0.9rem' }}>
          <label className="field">
            <span className="field-label">{dict.contactEmail}</span>
            <input type="email" required className="input" value={email} onChange={(e) => setEmail(e.target.value)} />
          </label>
          <button type="submit" className="btn btn-primary btn-block" disabled={loading}>
            {loading ? dict.loading : dict.confirm}
          </button>
        </form>
      ) : null}
      {step === 'new' ? (
        <form onSubmit={handleReset} style={{ display: 'flex', flexDirection: 'column', gap: '0.9rem' }}>
          <label className="field">
            <span className="field-label">{dict.newPassword}</span>
            <input type="password" required minLength={8} autoComplete="new-password" className="input" value={newPassword} onChange={(e) => setNewPassword(e.target.value)} />
          </label>
          <button type="submit" className="btn btn-primary btn-block" disabled={loading}>
            {loading ? dict.loading : dict.saveChanges}
          </button>
        </form>
      ) : null}

      <Link href="/auth/signin" style={{ textAlign: 'center', fontSize: '0.88rem', color: 'var(--primary)' }}>
        {dict.navSignIn}
      </Link>
    </div>
  );
}
