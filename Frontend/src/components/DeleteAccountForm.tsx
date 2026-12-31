'use client';

import React, { useState } from 'react';
import Link from 'next/link';
import { useRouter } from 'next/navigation';
import { apiProxy, authPost, ClientApiError } from '@/lib/api-client';
import { useApp } from './AppShell';

export function DeleteAccountForm() {
  const router = useRouter();
  const { user, dict, setUser, toast } = useApp();
  const [password, setPassword] = useState('');
  const [error, setError] = useState('');
  const [deleting, setDeleting] = useState(false);

  if (!user) {
    return (
      <Link href="/auth/signin?next=%2Faccount%2Fdelete" className="btn btn-primary">
        {dict.navSignIn}
      </Link>
    );
  }

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    setDeleting(true);
    setError('');
    try {
      await apiProxy('auth/delete-account', { method: 'POST', body: JSON.stringify({ password }) });
      await authPost('logout').catch(() => undefined);
      setUser(null);
      toast(dict.deleteAccountDone, 'success');
      router.push('/');
      router.refresh();
    } catch (err) {
      const status = err instanceof ClientApiError ? err.status : 0;
      if (status === 400) setError(dict.deleteAccountWrongPassword);
      else if (status === 409) setError(dict.deleteAccountLastAdmin);
      else setError(err instanceof Error ? err.message : dict.contactError);
    } finally {
      setDeleting(false);
    }
  };

  return (
    <form onSubmit={handleSubmit} style={{ display: 'flex', flexDirection: 'column', gap: '0.9rem' }}>
      <p style={{ margin: 0, fontWeight: 600 }}>
        {user.email} · {dict.deleteAccountFinal}
      </p>
      {error ? <div className="alert alert-error">{error}</div> : null}
      <label className="field">
        <span className="field-label">{dict.deleteAccountPassword}</span>
        <input
          type="password"
          required
          autoComplete="current-password"
          className="input"
          value={password}
          onChange={(e) => setPassword(e.target.value)}
        />
      </label>
      <div style={{ display: 'flex', gap: '0.6rem', flexWrap: 'wrap' }}>
        <button type="submit" className="btn btn-danger" disabled={deleting}>
          {deleting ? dict.loading : dict.deleteAccountBtn}
        </button>
        <Link href="/profile" className="btn btn-secondary">
          {dict.cancel}
        </Link>
      </div>
    </form>
  );
}
