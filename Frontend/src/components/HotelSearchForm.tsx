'use client';

import React, { useState } from 'react';
import { useRouter } from 'next/navigation';
import { Search } from 'lucide-react';
import { addDays, stayQuery, type Stay } from '@/lib/hotel';
import { useApp } from './AppShell';
import styles from './Hotel.module.css';

const GUESTS = [0, 1, 2, 3, 4, 5, 6];

export function HotelSearchForm({ stay, today }: { stay: Stay | null; today: string }) {
  const router = useRouter();
  const { dict } = useApp();
  const [form, setForm] = useState<Stay>(
    stay ?? { checkIn: addDays(today, 1), checkOut: addDays(today, 2), adults: 2, children: 0 }
  );

  const setCheckIn = (checkIn: string) =>
    setForm((f) => ({ ...f, checkIn, checkOut: checkIn && f.checkOut <= checkIn ? addDays(checkIn, 1) : f.checkOut }));

  const submit = (e: React.FormEvent) => {
    e.preventDefault();
    router.push(`/hotels?${stayQuery(form)}`);
  };

  const guestSelect = (key: 'adults' | 'children', label: string, min: number) => (
    <label className="field">
      <span className="field-label">{label}</span>
      <select className="select" value={form[key]} onChange={(e) => setForm({ ...form, [key]: Number(e.target.value) })}>
        {GUESTS.filter((n) => n >= min).map((n) => (
          <option key={n} value={n}>
            {n}
          </option>
        ))}
      </select>
    </label>
  );

  return (
    <form className={`card ${styles.search}`} onSubmit={submit}>
      <label className="field">
        <span className="field-label">{dict.hotelCheckIn}</span>
        <input
          type="date"
          required
          className="input"
          min={today}
          value={form.checkIn}
          onChange={(e) => setCheckIn(e.target.value)}
        />
      </label>
      <label className="field">
        <span className="field-label">{dict.hotelCheckOut}</span>
        <input
          type="date"
          required
          className="input"
          min={form.checkIn ? addDays(form.checkIn, 1) : today}
          value={form.checkOut}
          onChange={(e) => setForm({ ...form, checkOut: e.target.value })}
        />
      </label>
      {guestSelect('adults', dict.hotelAdults, 1)}
      {guestSelect('children', dict.hotelChildren, 0)}
      <button type="submit" className="btn btn-primary">
        <Search size={16} /> {dict.hotelSearchButton}
      </button>
    </form>
  );
}
