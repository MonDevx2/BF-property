'use client';

import React, { useState } from 'react';
import Link from 'next/link';
import type { Property } from '@/lib/types';
import { useApp } from './AppShell';
import { PropertyCard } from './PropertyCard';

export function FavoritesClient({ initialItems }: { initialItems: Property[] }) {
  const { dict } = useApp();
  const [items, setItems] = useState(initialItems);

  const handleChanged = (id: string, isFavorite: boolean) => {
    if (!isFavorite) {
      setItems((prev) => prev.filter((item) => item.id !== id));
    }
  };

  if (items.length === 0) {
    return (
      <div className="empty-state">
        <p>{dict.emptyFavorites}</p>
        <Link href="/properties" className="btn btn-primary btn-sm" style={{ marginTop: '0.75rem' }}>
          {dict.navProperties}
        </Link>
      </div>
    );
  }

  return (
    <div className="property-grid">
      {items.map((item) => (
        <PropertyCard key={item.id} property={item} onFavoriteChanged={handleChanged} />
      ))}
    </div>
  );
}
