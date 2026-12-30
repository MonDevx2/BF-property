'use client';

import React, { useState } from 'react';
import { Calendar, Send } from 'lucide-react';
import { useApp } from './AppShell';
import { apiProxy } from '@/lib/api-client';
import styles from './ContactOwnerForm.module.css';

const TIME_SLOTS = ['09:00-11:00', '11:00-13:00', '13:00-15:00', '15:00-17:00', '17:00-19:00'];

export function ContactOwnerForm({ propertyId }: { propertyId: string }) {
  const { user, dict, toast } = useApp();
  const [name, setName] = useState(user?.display_name ?? '');
  const [email, setEmail] = useState(user?.email ?? '');
  const [phone, setPhone] = useState(user?.phone ?? '');
  const [preferredDate, setPreferredDate] = useState('');
  const [preferredTime, setPreferredTime] = useState('');
  const [message, setMessage] = useState('');
  const [status, setStatus] = useState<'idle' | 'loading' | 'success' | 'error'>('idle');
  const [errorMsg, setErrorMsg] = useState('');

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    if (name.trim().length < 2 || !email.includes('@') || phone.trim().length < 6) {
      setStatus('error');
      setErrorMsg(dict.contactError);
      return;
    }
    setStatus('loading');
    setErrorMsg('');
    try {
      await apiProxy(`properties/${propertyId}/inquiries`, {
        method: 'POST',
        body: JSON.stringify({
          name: name.trim(),
          email: email.trim(),
          phone: phone.trim(),
          message: message.trim(),
          preferred_date: preferredDate || null,
          preferred_time: preferredTime || null,
        }),
      });
      setStatus('success');
      setMessage('');
      setPreferredDate('');
      setPreferredTime('');
      toast(dict.contactSuccess, 'success');
    } catch (err) {
      setStatus('error');
      setErrorMsg(err instanceof Error ? err.message : dict.contactError);
      toast(dict.contactError, 'error');
    }
  };

  return (
    <form className={`card ${styles.form}`} onSubmit={handleSubmit}>
      <h3>{dict.contactOwnerTitle}</h3>

      {status === 'success' ? (
        <div className="alert alert-success">{dict.contactSuccess}</div>
      ) : null}
      {status === 'error' && errorMsg ? (
        <div className="alert alert-error">{errorMsg}</div>
      ) : null}

      <label className="field">
        <span className="field-label">{dict.contactName}</span>
        <input type="text" required className="input" value={name} onChange={(e) => setName(e.target.value)} />
      </label>

      <label className="field">
        <span className="field-label">{dict.contactEmail}</span>
        <input type="email" required className="input" value={email} onChange={(e) => setEmail(e.target.value)} />
      </label>

      <label className="field">
        <span className="field-label">{dict.contactPhone}</span>
        <input type="tel" required className="input" value={phone} onChange={(e) => setPhone(e.target.value)} />
      </label>

      <div style={{ display: 'grid', gridTemplateColumns: '1fr 1fr', gap: '0.6rem' }}>
        <label className="field">
          <span className="field-label" style={{ display: 'inline-flex', alignItems: 'center', gap: 4 }}>
            <Calendar size={13} /> {dict.viewingDate}
          </span>
          <input
            type="date"
            className="input"
            value={preferredDate}
            onChange={(e) => setPreferredDate(e.target.value)}
          />
        </label>
        <label className="field">
          <span className="field-label">{dict.viewingTime}</span>
          <select className="select" value={preferredTime} onChange={(e) => setPreferredTime(e.target.value)}>
            <option value="">-</option>
            {TIME_SLOTS.map((slot) => (
              <option key={slot} value={slot}>{slot}</option>
            ))}
          </select>
        </label>
      </div>

      <label className="field">
        <span className="field-label">{dict.contactMessage}</span>
        <textarea className="textarea" value={message} onChange={(e) => setMessage(e.target.value)} />
      </label>

      <button type="submit" className="btn btn-primary btn-block" disabled={status === 'loading'}>
        <Send size={16} />
        <span>{status === 'loading' ? dict.loading : dict.contactSubmit}</span>
      </button>
    </form>
  );
}
