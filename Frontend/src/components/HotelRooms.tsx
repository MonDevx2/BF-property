'use client';

import React, { useState } from 'react';
import Link from 'next/link';
import { BedDouble, Maximize, Users } from 'lucide-react';
import type { HotelOffer, HotelRoomType } from '@/lib/types';
import { fill, formatBaht, roomName, stayQuery, type Stay } from '@/lib/hotel';
import { useApp } from './AppShell';
import styles from './Hotel.module.css';

const FEW_ROOMS = 3;

function RoomPhoto({ src, alt }: { src: string | null; alt: string }) {
  const [broken, setBroken] = useState(false);
  if (!src?.startsWith('https://') || broken) {
    return (
      <div className={styles.noPhoto}>
        <BedDouble size={34} aria-hidden="true" />
      </div>
    );
  }
  return (
    <img
      src={src}
      alt={alt}
      className={styles.photo}
      loading="lazy"
      // The photo can fail before this code runs, and then onError never comes
      ref={(img) => {
        if (img?.complete && img.naturalWidth === 0) setBroken(true);
      }}
      onError={() => setBroken(true)}
    />
  );
}

function Room({ room, children }: { room: HotelRoomType; children: React.ReactNode }) {
  const { dict, locale } = useApp();
  const name = roomName(room, locale);
  return (
    <article className={`card ${styles.room}`}>
      <RoomPhoto src={room.photo_url} alt={name} />
      <div className={styles.roomBody}>
        <h3 className={styles.roomName}>{name}</h3>
        <div className={styles.facts}>
          <span>
            <Users size={15} />
            {fill(dict.hotelRoomGuests, { adults: room.max_adults, children: room.max_children })}
          </span>
          <span>
            <Maximize size={15} /> {room.size_sqm} m²
          </span>
          {room.bed_type ? (
            <span>
              <BedDouble size={15} /> {room.bed_type}
            </span>
          ) : null}
        </div>
        {room.description ? <p className={styles.roomText}>{room.description}</p> : null}
        <div className={styles.amenities}>
          {room.amenities.map((a) => (
            <span key={a} className="badge badge-type">
              {a}
            </span>
          ))}
        </div>
      </div>
      <div className={styles.roomPrice}>{children}</div>
    </article>
  );
}

/** Baht is what the hotel charges; the visitor's own currency is only a guide. */
function Price({ baht }: { baht: number }) {
  const { locale, currency, formatMoney } = useApp();
  return (
    <div className={styles.price}>
      {formatBaht(baht, locale)}
      {currency !== 'THB' ? <span className={styles.small}> ≈ {formatMoney(baht)}</span> : null}
    </div>
  );
}

export function HotelRoomList({ rooms }: { rooms: HotelRoomType[] }) {
  const { dict } = useApp();
  return (
    <div className={styles.rooms}>
      {rooms.map((room) => (
        <Room key={room.id} room={room}>
          <Price baht={room.base_price} />
          <div className={styles.small}>{dict.hotelPerNight}</div>
        </Room>
      ))}
    </div>
  );
}

export function HotelOfferList({ offers, stay }: { offers: HotelOffer[]; stay: Stay }) {
  const { dict } = useApp();
  return (
    <div className={styles.rooms}>
      {offers.map((offer) => (
        <Room key={offer.room_type.id} room={offer.room_type}>
          {offer.available_rooms <= FEW_ROOMS ? (
            <div className={styles.few}>{fill(dict.hotelRoomsLeft, { n: offer.available_rooms })}</div>
          ) : null}
          <div className={styles.small}>{fill(dict.hotelTotalFor, { n: offer.nights })}</div>
          <Price baht={offer.total_amount} />
          <div className={styles.small}>{dict.hotelTaxIncluded}</div>
          <Link
            href={`/hotels/book?room=${offer.room_type.id}&${stayQuery(stay)}`}
            className="btn btn-accent btn-block"
            style={{ marginTop: '0.6rem' }}
          >
            {dict.hotelBookRoom}
          </Link>
        </Room>
      ))}
    </div>
  );
}
