'use client';

import React, { useState } from 'react';
import Link from 'next/link';
import { BadgeCheck, BedDouble, Bell, Bookmark, CheckCheck, KeyRound, MessageSquare, TrendingDown } from 'lucide-react';
import type { AppNotification, NotificationsResponse } from '@/lib/types';
import type { Dictionary } from '@/lib/i18n/dictionaries/th';
import { useApp } from './AppShell';
import { apiProxy } from '@/lib/api-client';
import { formatMoment } from '@/lib/hotel';
import { sanitizeInternalLink } from '@/lib/property-helpers';

function kindIcon(kind: string) {
  if (kind.startsWith('hotel_')) return <BedDouble size={18} color="var(--accent)" />;
  if (kind.startsWith('rental_')) return <KeyRound size={18} color="var(--accent)" />;
  switch (kind) {
    case 'price_drop':
      return <TrendingDown size={18} color="#dc2626" />;
    case 'saved_search_match':
      return <Bookmark size={18} color="var(--primary)" />;
    case 'property_verified':
    case 'listing_approved':
    case 'role_approved':
      return <BadgeCheck size={18} color="#059669" />;
    case 'new_inquiry':
    case 'inquiry_reply':
    case 'appointment_update':
      return <MessageSquare size={18} color="#0f766e" />;
    default:
      return <Bell size={18} color="var(--primary)" />;
  }
}

/** The page's own language wins over the one the server wrote the alert in. */
function kindTitle(kind: string, dict: Dictionary): string | undefined {
  return {
    listing_approved: dict.notifListingApproved,
    listing_rejected: dict.notifListingRejected,
    role_approved: dict.notifRoleApproved,
    role_rejected: dict.notifRoleRejected,
    agency_invitation: dict.notifAgencyInvitation,
    lead_transferred: dict.notifLeadTransferred,
    hotel_booking_received: dict.notifHotelReceived,
    hotel_confirmed: dict.notifHotelConfirmed,
    hotel_cancelled: dict.notifHotelCancelled,
    hotel_slip_rejected: dict.notifHotelSlipRejected,
    hotel_refunded: dict.notifHotelRefunded,
    hotel_booking_failed: dict.notifHotelFailed,
  }[kind];
}

export function NotificationsClient({ initial }: { initial: NotificationsResponse }) {
  const { dict, locale, refreshNotificationsCount, toast } = useApp();
  const [items, setItems] = useState<AppNotification[]>(initial.items);

  const markRead = async (id: string) => {
    try {
      await apiProxy(`notifications/${id}/read`, { method: 'PATCH' });
      setItems((prev) => prev.map((n) => (n.id === id ? { ...n, is_read: true } : n)));
      await refreshNotificationsCount();
    } catch {
      toast(dict.contactError, 'error');
    }
  };

  const markAll = async () => {
    try {
      await apiProxy('notifications/read-all', { method: 'POST' });
      setItems((prev) => prev.map((n) => ({ ...n, is_read: true })));
      await refreshNotificationsCount();
    } catch {
      toast(dict.contactError, 'error');
    }
  };

  if (items.length === 0) {
    return <div className="empty-state">{dict.emptyNotifications}</div>;
  }

  return (
    <div>
      <div style={{ display: 'flex', justifyContent: 'flex-end', marginBottom: '1rem' }}>
        <button type="button" className="btn btn-secondary btn-sm" onClick={() => void markAll()}>
          <CheckCheck size={15} /> {dict.markAllRead}
        </button>
      </div>
      <div style={{ display: 'flex', flexDirection: 'column', gap: '0.7rem' }}>
        {items.map((n) => (
          <div
            key={n.id}
            className="card"
            style={{
              padding: '1rem',
              display: 'flex',
              alignItems: 'flex-start',
              gap: '0.85rem',
              borderLeft: n.is_read ? undefined : '4px solid var(--primary)',
              opacity: n.is_read ? 0.8 : 1,
            }}
          >
            <div style={{ marginTop: 2 }}>{kindIcon(n.kind)}</div>
            <div style={{ flex: 1 }}>
              <div style={{ fontWeight: 700 }}>{kindTitle(n.kind, dict) ?? n.title}</div>
              <div style={{ fontSize: '0.9rem', color: 'var(--text-muted)', marginTop: 2 }}>{n.body}</div>
              <div style={{ fontSize: '0.78rem', color: 'var(--text-subtle)', marginTop: 4 }}>
                {formatMoment(n.created_at, locale)}
              </div>
            </div>
            <div style={{ display: 'flex', gap: '0.4rem', flexWrap: 'wrap' }}>
              {(() => {
                const safeLink = sanitizeInternalLink(n.link);
                return safeLink ? (
                  <Link
                    href={safeLink}
                    className="btn btn-primary btn-sm"
                    onClick={() => {
                      if (!n.is_read) void markRead(n.id);
                    }}
                  >
                    {n.kind.startsWith('hotel_')
                      ? dict.hotelViewBooking
                      : n.kind.startsWith('rental_')
                        ? dict.rentalOpen
                        : dict.exploreListings}
                  </Link>
                ) : null;
              })()}
              {!n.is_read ? (
                <button type="button" className="btn btn-ghost btn-sm" onClick={() => void markRead(n.id)}>
                  ✓
                </button>
              ) : null}
            </div>
          </div>
        ))}
      </div>
    </div>
  );
}
