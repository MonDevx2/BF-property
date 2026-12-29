'use client';

import React, { useState } from 'react';
import Link from 'next/link';
import { useRouter } from 'next/navigation';
import { Camera, KeyRound, Pencil } from 'lucide-react';
import type { ApiResponse, UserProfile } from '@/lib/types';
import { useApp } from './AppShell';
import { apiProxy } from '@/lib/api-client';
import { getGenderLabel, resolveImageUrl } from '@/lib/property-helpers';

export function ProfileView({ initialUser }: { initialUser: UserProfile }) {
  const { locale, dict, setUser, toast } = useApp();
  const [profile, setProfile] = useState(initialUser);
  const [uploading, setUploading] = useState(false);

  const handleAvatar = async (e: React.ChangeEvent<HTMLInputElement>) => {
    const file = e.target.files?.[0];
    if (!file) return;
    setUploading(true);
    try {
      const formData = new FormData();
      formData.append('file', file);
      const res = await apiProxy<ApiResponse<UserProfile>>('users/me/avatar', {
        method: 'POST',
        body: formData,
      });
      setProfile(res.data);
      setUser(res.data);
      toast(dict.saveChanges, 'success');
    } catch (err) {
      toast(err instanceof Error ? err.message : 'Upload failed', 'error');
    } finally {
      setUploading(false);
    }
  };

  const avatar = profile.photo_url ? resolveImageUrl(profile.photo_url) : null;

  return (
    <div className="card" style={{ padding: '1.75rem', maxWidth: 680 }}>
      <div style={{ display: 'flex', alignItems: 'center', gap: '1.25rem', flexWrap: 'wrap', marginBottom: '1.5rem' }}>
        <div style={{ position: 'relative' }}>
          {avatar ? (
            <img
              src={avatar}
              alt={profile.display_name}
              style={{ width: 88, height: 88, borderRadius: '50%', objectFit: 'cover', border: '2px solid var(--border)' }}
            />
          ) : (
            <div
              style={{
                width: 88,
                height: 88,
                borderRadius: '50%',
                background: 'var(--primary-soft)',
                color: 'var(--primary)',
                display: 'flex',
                alignItems: 'center',
                justifyContent: 'center',
                fontSize: '2rem',
                fontWeight: 700,
              }}
            >
              {profile.display_name.slice(0, 1).toUpperCase()}
            </div>
          )}
        </div>
        <div style={{ flex: 1, minWidth: 200 }}>
          <h2 style={{ margin: 0 }}>{profile.display_name}</h2>
          <p style={{ margin: '0.25rem 0', color: 'var(--text-muted)' }}>{profile.email}</p>
          <label className="btn btn-secondary btn-sm" style={{ marginTop: '0.45rem', cursor: 'pointer' }}>
            <Camera size={15} />
            <span>{uploading ? dict.loading : dict.uploadAvatar}</span>
            <input type="file" accept="image/jpeg,image/png,image/webp" hidden onChange={handleAvatar} />
          </label>
        </div>
      </div>

      <div style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fit, minmax(180px, 1fr))', gap: '1rem', marginBottom: '1.5rem' }}>
        <div className="card" style={{ padding: '0.9rem', background: 'var(--surface-alt)' }}>
          <div style={{ fontSize: '0.78rem', color: 'var(--text-subtle)' }}>{dict.phone}</div>
          <div style={{ fontWeight: 600 }}>{profile.phone || '-'}</div>
        </div>
        <div className="card" style={{ padding: '0.9rem', background: 'var(--surface-alt)' }}>
          <div style={{ fontSize: '0.78rem', color: 'var(--text-subtle)' }}>{dict.gender}</div>
          <div style={{ fontWeight: 600 }}>{getGenderLabel(profile.gender, locale)}</div>
        </div>
        <div className="card" style={{ padding: '0.9rem', background: 'var(--surface-alt)' }}>
          <div style={{ fontSize: '0.78rem', color: 'var(--text-subtle)' }}>{dict.birthday}</div>
          <div style={{ fontWeight: 600 }}>{profile.birthday || '-'}</div>
        </div>
      </div>

      <div style={{ display: 'flex', gap: '0.65rem', flexWrap: 'wrap' }}>
        <Link href="/profile/edit" className="btn btn-primary btn-sm">
          <Pencil size={15} />
          <span>{dict.editProfile}</span>
        </Link>
        <Link href="/profile/change-password" className="btn btn-secondary btn-sm">
          <KeyRound size={15} />
          <span>{dict.changePassword}</span>
        </Link>
      </div>
    </div>
  );
}

export function EditProfileForm({ initialUser }: { initialUser: UserProfile }) {
  const router = useRouter();
  const { dict, setUser, toast } = useApp();
  const [displayName, setDisplayName] = useState(initialUser.display_name);
  const [phone, setPhone] = useState(initialUser.phone ?? '');
  const [gender, setGender] = useState(initialUser.gender ? String(initialUser.gender) : '');
  const [birthday, setBirthday] = useState(initialUser.birthday ?? '');
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState('');

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    setSaving(true);
    setError('');
    try {
      const res = await apiProxy<ApiResponse<UserProfile>>('users/me', {
        method: 'PUT',
        body: JSON.stringify({
          display_name: displayName.trim(),
          phone: phone.trim() || null,
          gender: gender ? Number(gender) : null,
          birthday: birthday || null,
        }),
      });
      setUser(res.data);
      toast(dict.saveChanges, 'success');
      router.push('/profile');
      router.refresh();
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Update failed');
    } finally {
      setSaving(false);
    }
  };

  return (
    <form className="card" style={{ padding: '1.75rem', maxWidth: 520, display: 'flex', flexDirection: 'column', gap: '1rem' }} onSubmit={handleSubmit}>
      <h2 style={{ margin: 0 }}>{dict.editProfile}</h2>
      {error ? <div className="alert alert-error">{error}</div> : null}

      <label className="field">
        <span className="field-label">{dict.displayName}</span>
        <input className="input" required minLength={2} value={displayName} onChange={(e) => setDisplayName(e.target.value)} />
      </label>

      <label className="field">
        <span className="field-label">{dict.phone}</span>
        <input className="input" type="tel" value={phone} onChange={(e) => setPhone(e.target.value)} />
      </label>

      <label className="field">
        <span className="field-label">{dict.gender}</span>
        <select className="select" value={gender} onChange={(e) => setGender(e.target.value)}>
          <option value="">-</option>
          <option value="1">Female / หญิง</option>
          <option value="2">Male / ชาย</option>
          <option value="3">LGBTQ+</option>
        </select>
      </label>

      <label className="field">
        <span className="field-label">{dict.birthday}</span>
        <input className="input" type="date" value={birthday} onChange={(e) => setBirthday(e.target.value)} />
      </label>

      <div style={{ display: 'flex', gap: '0.6rem' }}>
        <button type="submit" className="btn btn-primary" disabled={saving}>
          {saving ? dict.loading : dict.saveChanges}
        </button>
        <Link href="/profile" className="btn btn-secondary">
          {dict.cancel}
        </Link>
      </div>
    </form>
  );
}

export function ChangePasswordForm() {
  const router = useRouter();
  const { dict, toast } = useApp();
  const [currentPassword, setCurrentPassword] = useState('');
  const [newPassword, setNewPassword] = useState('');
  const [confirmPassword, setConfirmPassword] = useState('');
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState('');

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    if (newPassword !== confirmPassword) {
      setError('Passwords do not match');
      return;
    }
    setSaving(true);
    setError('');
    try {
      await apiProxy('auth/change-password', {
        method: 'PUT',
        body: JSON.stringify({
          current_password: currentPassword,
          new_password: newPassword,
        }),
      });
      toast(dict.saveChanges, 'success');
      router.push('/profile');
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Failed to change password');
    } finally {
      setSaving(false);
    }
  };

  return (
    <form className="card" style={{ padding: '1.75rem', maxWidth: 480, display: 'flex', flexDirection: 'column', gap: '1rem' }} onSubmit={handleSubmit}>
      <h2 style={{ margin: 0 }}>{dict.changePassword}</h2>
      {error ? <div className="alert alert-error">{error}</div> : null}

      <label className="field">
        <span className="field-label">{dict.currentPassword}</span>
        <input className="input" type="password" required value={currentPassword} onChange={(e) => setCurrentPassword(e.target.value)} />
      </label>

      <label className="field">
        <span className="field-label">{dict.newPassword}</span>
        <input className="input" type="password" required minLength={8} value={newPassword} onChange={(e) => setNewPassword(e.target.value)} />
      </label>

      <label className="field">
        <span className="field-label">{dict.confirmPassword}</span>
        <input className="input" type="password" required minLength={8} value={confirmPassword} onChange={(e) => setConfirmPassword(e.target.value)} />
      </label>

      <div style={{ display: 'flex', gap: '0.6rem' }}>
        <button type="submit" className="btn btn-primary" disabled={saving}>
          {saving ? dict.loading : dict.saveChanges}
        </button>
        <Link href="/profile" className="btn btn-secondary">
          {dict.cancel}
        </Link>
      </div>
    </form>
  );
}
