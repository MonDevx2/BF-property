'use client';

import React, { useState } from 'react';
import dynamic from 'next/dynamic';
import { useRouter } from 'next/navigation';
import { Columns2, LayoutGrid, Map as MapIcon, X } from 'lucide-react';
import type { Property, SearchFiltersState, TransitStation } from '@/lib/types';
import { useApp } from './AppShell';
import { PropertyCard } from './PropertyCard';
import { buildSearchQuery } from '@/lib/property-helpers';
import type { MapBounds, MapRadiusSearch } from './PropertyMapExplorer';

const PropertyMapExplorer = dynamic(() => import('./PropertyMapExplorer'), { ssr: false });

export function PropertiesExplorerClient({
  properties,
  filters,
  initialView,
  transitStations = [],
}: {
  properties: Property[];
  filters: SearchFiltersState;
  initialView: 'list' | 'split' | 'map';
  transitStations?: TransitStation[];
}) {
  const router = useRouter();
  const { dict } = useApp();
  const [view, setView] = useState<'list' | 'split' | 'map'>(initialView);

  const selectedStation = filters.transit_station
    ? transitStations.find((s) => s.code === filters.transit_station) ?? null
    : null;

  const activeCircle = selectedStation
    ? {
        lat: selectedStation.latitude,
        lng: selectedStation.longitude,
        radiusKm: Number(filters.radius_km) || 1.5,
        color: selectedStation.line_color,
        label: `${selectedStation.name_th} (${selectedStation.line_name})`,
      }
    : filters.center_lat && filters.center_lng
      ? {
          lat: Number(filters.center_lat),
          lng: Number(filters.center_lng),
          radiusKm: Number(filters.radius_km) || 3,
          color: '#14428a',
          label: `${Number(filters.radius_km) || 3} km`,
        }
      : null;

  const switchView = (next: 'list' | 'split' | 'map') => {
    setView(next);
    const qs = buildSearchQuery(filters);
    const suffix = next === 'list' ? '' : `${qs ? '&' : ''}view=${next}`;
    router.replace(`/properties${qs || suffix ? `?${qs}${suffix}` : ''}`, { scroll: false });
  };

  const applyBounds = (b: MapBounds) => {
    const next: SearchFiltersState = {
      ...filters,
      min_lat: String(b.minLat),
      max_lat: String(b.maxLat),
      min_lng: String(b.minLng),
      max_lng: String(b.maxLng),
      transit_station: '',
      center_lat: '',
      center_lng: '',
      radius_km: '',
      page: '1',
    };
    const qs = buildSearchQuery(next);
    router.push(`/properties?${qs}&view=${view}`);
  };

  const applyRadius = (r: MapRadiusSearch) => {
    const next: SearchFiltersState = {
      ...filters,
      min_lat: '',
      max_lat: '',
      min_lng: '',
      max_lng: '',
      transit_station: '',
      center_lat: String(r.centerLat),
      center_lng: String(r.centerLng),
      radius_km: String(r.radiusKm),
      page: '1',
    };
    const qs = buildSearchQuery(next);
    router.push(`/properties?${qs}&view=${view}`);
  };

  const clearBounds = () => {
    const next: SearchFiltersState = {
      ...filters,
      min_lat: '',
      max_lat: '',
      min_lng: '',
      max_lng: '',
      transit_station: '',
      center_lat: '',
      center_lng: '',
      radius_km: '',
      page: '1',
    };
    const qs = buildSearchQuery(next);
    const suffix = view === 'list' ? '' : `${qs ? '&' : ''}view=${view}`;
    router.push(`/properties${qs || suffix ? `?${qs}${suffix}` : ''}`);
  };

  const hasBounds = Boolean(
    filters.min_lat || filters.max_lat || filters.min_lng || filters.max_lng || filters.center_lat || filters.transit_station
  );

  return (
    <div>
      <div
        style={{
          display: 'flex',
          alignItems: 'center',
          justifyContent: 'space-between',
          gap: '0.75rem',
          flexWrap: 'wrap',
          margin: '1rem 0',
        }}
      >
        <div style={{ display: 'flex', gap: '0.4rem' }} role="group" aria-label="View mode">
          <button
            type="button"
            className={`btn btn-sm ${view === 'list' ? 'btn-primary' : 'btn-secondary'}`}
            onClick={() => switchView('list')}
          >
            <LayoutGrid size={14} /> {dict.viewList}
          </button>
          <button
            type="button"
            className={`btn btn-sm ${view === 'split' ? 'btn-primary' : 'btn-secondary'}`}
            onClick={() => switchView('split')}
          >
            <Columns2 size={14} /> {dict.viewSplit}
          </button>
          <button
            type="button"
            className={`btn btn-sm ${view === 'map' ? 'btn-primary' : 'btn-secondary'}`}
            onClick={() => switchView('map')}
          >
            <MapIcon size={14} /> {dict.viewMap}
          </button>
        </div>

        {hasBounds ? (
          <button type="button" className="btn btn-secondary btn-sm" onClick={clearBounds}>
            <X size={14} /> {dict.clearMapArea}
          </button>
        ) : null}
      </div>

      {view === 'map' ? (
        <PropertyMapExplorer
          properties={properties}
          height={580}
          onSearchArea={applyBounds}
          onSearchRadius={applyRadius}
          activeCircle={activeCircle}
          transitStations={transitStations}
        />
      ) : view === 'split' ? (
        <div
          style={{
            display: 'grid',
            gridTemplateColumns: 'repeat(auto-fit, minmax(320px, 1fr))',
            gap: '1rem',
            alignItems: 'start',
          }}
        >
          <div style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fill, minmax(260px, 1fr))', gap: '1rem' }}>
            {properties.length === 0 ? (
              <div className="empty-state" style={{ gridColumn: '1 / -1' }}>{dict.emptyProperties}</div>
            ) : (
              properties.map((item) => <PropertyCard key={item.id} property={item} />)
            )}
          </div>
          <div style={{ position: 'sticky', top: 88 }}>
            <PropertyMapExplorer
              properties={properties}
              height={580}
              onSearchArea={applyBounds}
              onSearchRadius={applyRadius}
              activeCircle={activeCircle}
              transitStations={transitStations}
            />
          </div>
        </div>
      ) : properties.length === 0 ? (
        <div className="empty-state">{dict.emptyProperties}</div>
      ) : (
        <div className="property-grid">
          {properties.map((item) => (
            <PropertyCard key={item.id} property={item} />
          ))}
        </div>
      )}
    </div>
  );
}
