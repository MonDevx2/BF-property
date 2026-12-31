'use client';

import React, { useState } from 'react';
import Link from 'next/link';
import { useRouter } from 'next/navigation';
import { BadgeCheck, Bell, Bookmark, Camera, KeyRound, MessageSquare, Pencil, ShieldCheck } from 'lucide-react';
import type { ApiResponse, UserProfile } from '@/lib/types';
import { useApp } from './AppShell';
import { apiProxy, authPost } from '@/lib/api-client';
import { isStaff, roleLabel } from '@/lib/roles';
import { getGenderLabel, resolveImageUrl } from '@/lib/property-helpers';

export function ProfileView({ initialUser }: { initialUser: UserProfile }) {
  const { locale, dict, setUser, toast } = useApp();
  const [profile, setProfile] = useState(initialUser);
  const [uploading, setUploading] = useState(false);
  const [verifyToken, setVerifyToken] = useState('');
  const [showVerifyBox, setShowVerifyBox] = useState(false);
  const [verifying, setVerifying] = useState(false);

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

  const requestVerification = async () => {
    setVerifying(true);
    try {
      const res = await apiProxy<ApiResponse<{ message: string; verification_token?: string }>>(
        'auth/request-email-verification',
        { method: 'POST' }
      );
      // Only a developer's computer without a mail server answers with the token itself
      if (res.data.verification_token) {
        setShowVerifyBox(true);
        setVerifyToken(res.data.verification_token);
      }
      toast(dict.verifyEmailSent, 'info');
    } catch {
      toast(dict.contactError, 'error');
    } finally {
      setVerifying(false);
    }
  };

  const submitVerification = async () => {
    if (!verifyToken.trim()) return;
    setVerifying(true);
    try {
      await apiProxy('auth/verify-email', {
        method: 'POST',
        body: JSON.stringify({ token: verifyToken.trim() }),
      });
      const refreshed = await apiProxy<ApiResponse<UserProfile>>('users/me');
      setProfile(refreshed.data);
      setUser(refreshed.data);
      setShowVerifyBox(false);
      setVerifyToken('');
      toast(dict.emailVerified, 'success');
    } catch {
      toast(dict.contactError, 'error');
    } finally {
      setVerifying(false);
    }
  };

  const avatar = profile.photo_url ? resolveImageUrl(profile.photo_url) : null;
  const isVerified = Boolean(profile.email_verified_at);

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
          <h2 style={{ margin: 0, display: 'flex', alignItems: 'center', gap: '0.5rem', flexWrap: 'wrap' }}>
            {profile.display_name}
            {isVerified ? (
              <span className="badge" style={{ background: '#059669', color: '#fff', display: 'inline-flex', alignItems: 'center', gap: 4 }}>
                <BadgeCheck size={13} /> {dict.emailVerified}
              </span>
            ) : (
              <span className="badge" style={{ background: '#d97706', color: '#fff' }}>
                {dict.emailUnverified}
              </span>
            )}
          </h2>
          <p style={{ margin: '0.25rem 0', color: 'var(--text-muted)' }}>{profile.email}</p>
          <div style={{ display: 'flex', gap: '0.5rem', flexWrap: 'wrap', marginTop: '0.45rem' }}>
            <label className="btn btn-secondary btn-sm" style={{ cursor: 'pointer' }}>
              <Camera size={15} />
              <span>{uploading ? dict.loading : dict.uploadAvatar}</span>
              <input type="file" accept="image/jpeg,image/png,image/webp" hidden onChange={handleAvatar} />
            </label>
            {!isVerified ? (
              <button type="button" className="btn btn-accent btn-sm" disabled={verifying} onClick={() => void requestVerification()}>
                <BadgeCheck size={15} /> {dict.verifyEmailBtn}
              </button>
            ) : null}
          </div>
        </div>
      </div>

      {showVerifyBox && !isVerified ? (
        <div className="card" style={{ padding: '0.9rem', background: 'var(--surface-alt)', marginBottom: '1.25rem', display: 'flex', gap: '0.5rem', flexWrap: 'wrap', alignItems: 'center' }}>
          <input
            className="input"
            style={{ flex: 1, minWidth: 220 }}
            placeholder={dict.verifyTokenLabel}
            value={verifyToken}
            onChange={(e) => setVerifyToken(e.target.value)}
          />
          <button type="button" className="btn btn-primary btn-sm" disabled={verifying} onClick={() => void submitVerification()}>
            {dict.confirmVerifyEmail}
          </button>
        </div>
      ) : null}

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
        <div className="card" style={{ padding: '0.9rem', background: 'var(--surface-alt)' }}>
          <div style={{ fontSize: '0.78rem', color: 'var(--text-subtle)' }}>{dict.roleLabel}</div>
          <div style={{ fontWeight: 600 }}>{roleLabel(profile.role, dict)}</div>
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
        <Link href="/inquiries" className="btn btn-secondary btn-sm">
          <MessageSquare size={15} />
          <span>{dict.inquiriesTitle}</span>
        </Link>
        <Link href="/saved-searches" className="btn btn-secondary btn-sm">
          <Bookmark size={15} />
          <span>{dict.savedSearchesTitle}</span>
        </Link>
        <Link href="/notifications" className="btn btn-secondary btn-sm">
          <Bell size={15} />
          <span>{dict.notificationsTitle}</span>
        </Link>
        {isStaff(profile) ? (
          <Link href="/admin" className="btn btn-accent btn-sm">
            <ShieldCheck size={15} />
            <span>{dict.adminPanel}</span>
          </Link>
        ) : null}
      </div>

      <p style={{ margin: '1.5rem 0 0', fontSize: '0.86rem' }}>
        <Link href="/privacy">{dict.privacyTitle}</Link>
        {' · '}
        <Link href="/account/delete">{dict.deleteAccountLink}</Link>
      </p>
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
  const [bio, setBio] = useState(initialUser.bio ?? '');
  const [agencyName, setAgencyName] = useState(initialUser.agency_name ?? '');
  const [licenseNo, setLicenseNo] = useState(initialUser.license_no ?? '');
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
          bio: bio.trim() || null,
          agency_name: agencyName.trim() || null,
          license_no: licenseNo.trim() || null,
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
    <form className="card" style={{ padding: '1.75rem', maxWidth: 540, display: 'flex', flexDirection: 'column', gap: '1rem' }} onSubmit={handleSubmit}>
      <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', flexWrap: 'wrap', gap: '0.5rem' }}>
        <h2 style={{ margin: 0 }}>{dict.editProfile}</h2>
        {initialUser.is_verified_agent ? (
          <span className="badge" style={{ background: '#059669', color: '#fff', display: 'inline-flex', alignItems: 'center', gap: 4 }}>
            <BadgeCheck size={13} /> {dict.verifiedAgent}
          </span>
        ) : null}
      </div>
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
        <span className="field-label">{dict.agencyLabel}</span>
        <input className="input" maxLength={120} value={agencyName} onChange={(e) => setAgencyName(e.target.value)} />
      </label>

      <label className="field">
        <span className="field-label">{dict.licenseLabel}</span>
        <input className="input" readOnly={initialUser.is_verified_agent && Boolean(initialUser.license_no)} maxLength={80} value={licenseNo} onChange={(e) => setLicenseNo(e.target.value)} />
      </label>

      <label className="field">
        <span className="field-label">{dict.bioLabel}</span>
        <textarea className="textarea" maxLength={1000} value={bio} onChange={(e) => setBio(e.target.value)} />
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
  const { dict, toast, setUser } = useApp();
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
      await authPost('logout').catch(() => undefined);
      setUser(null);
      toast(dict.saveChanges, 'success');
      router.push('/auth/signin');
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
