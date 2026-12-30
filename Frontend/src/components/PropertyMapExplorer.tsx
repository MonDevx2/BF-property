'use client';

import React, { useEffect, useRef, useState } from 'react';
import 'leaflet/dist/leaflet.css';
import { CircleDot, Search } from 'lucide-react';
import type { Property, TransitStation } from '@/lib/types';
import { useApp } from './AppShell';
import { formatPriceCompact } from '@/lib/currency';
import { getRentSuffix, resolveImageUrl } from '@/lib/property-helpers';

export interface MapBounds {
  minLat: number;
  maxLat: number;
  minLng: number;
  maxLng: number;
}

export interface MapRadiusSearch {
  centerLat: number;
  centerLng: number;
  radiusKm: number;
}

export interface ActiveMapCircle {
  lat: number;
  lng: number;
  radiusKm: number;
  color: string;
  label?: string;
}

interface PropertyMapExplorerProps {
  properties: Property[];
  height?: number;
  onSearchArea?: (bounds: MapBounds) => void;
  onSearchRadius?: (radius: MapRadiusSearch) => void;
  activeCircle?: ActiveMapCircle | null;
  transitStations?: TransitStation[];
}

function escapeHtml(raw: string): string {
  return raw
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;')
    .replace(/'/g, '&#39;');
}

interface ClusterBucket {
  latSum: number;
  lngSum: number;
  items: Property[];
}

function buildGridClusters(items: Property[], zoom: number): ClusterBucket[] {
  // Cluster aggressively when zoomed out; show individual price pills at zoom >= 12
  if (zoom >= 12) {
    return items.map((p) => ({ latSum: p.latitude, lngSum: p.longitude, items: [p] }));
  }
  const cellSizeDeg = zoom <= 6 ? 1.8 : zoom <= 8 ? 0.55 : zoom <= 10 ? 0.14 : 0.04;
  const buckets = new Map<string, ClusterBucket>();
  for (const p of items) {
    const gx = Math.floor(p.latitude / cellSizeDeg);
    const gy = Math.floor(p.longitude / cellSizeDeg);
    const key = `${gx}:${gy}`;
    const existing = buckets.get(key);
    if (existing) {
      existing.latSum += p.latitude;
      existing.lngSum += p.longitude;
      existing.items.push(p);
    } else {
      buckets.set(key, { latSum: p.latitude, lngSum: p.longitude, items: [p] });
    }
  }
  return Array.from(buckets.values());
}

export default function PropertyMapExplorer({
  properties,
  height = 520,
  onSearchArea,
  onSearchRadius,
  activeCircle = null,
  transitStations = [],
}: PropertyMapExplorerProps) {
  const { currency, locale, exchangeRates, dict } = useApp();
  const containerRef = useRef<HTMLDivElement | null>(null);
  const mapRef = useRef<import('leaflet').Map | null>(null);
  const layerGroupRef = useRef<import('leaflet').LayerGroup | null>(null);
  const [zoomLevel, setZoomLevel] = useState<number>(6);
  const [radiusKm, setRadiusKm] = useState<number>(activeCircle?.radiusKm ?? 3);

  useEffect(() => {
    let active = true;
    (async () => {
      const L = await import('leaflet');
      if (!active || !containerRef.current) return;

      if (!mapRef.current) {
        const map = L.map(containerRef.current).setView([13.7563, 100.5018], 6);
        L.tileLayer('https://tile.openstreetmap.org/{z}/{x}/{y}.png', {
          attribution: '&copy; OpenStreetMap contributors',
          maxZoom: 19,
        }).addTo(map);
        layerGroupRef.current = L.layerGroup().addTo(map);
        map.on('zoomend', () => {
          setZoomLevel(map.getZoom());
        });
        mapRef.current = map;
      }

      const group = layerGroupRef.current;
      const map = mapRef.current;
      if (!group || !map) return;
      group.clearLayers();

      // Active radius circle overlay
      if (activeCircle && Number.isFinite(activeCircle.lat) && Number.isFinite(activeCircle.lng)) {
        L.circle([activeCircle.lat, activeCircle.lng], {
          radius: activeCircle.radiusKm * 1000,
          color: activeCircle.color || '#14428a',
          fillColor: activeCircle.color || '#14428a',
          fillOpacity: 0.14,
          weight: 2,
          dashArray: '6, 4',
        }).addTo(group);

        const dotIcon = L.divIcon({
          className: '',
          html: `<div style="width:12px;height:12px;border-radius:999px;background:${escapeHtml(activeCircle.color || '#14428a')};border:2px solid #fff;box-shadow:0 2px 6px rgba(0,0,0,0.35);transform:translate(-50%,-50%);"></div>`,
          iconSize: [1, 1],
          iconAnchor: [0, 0],
        });
        const labelEl = document.createElement('div');
        labelEl.textContent = activeCircle.label || `${activeCircle.radiusKm} km`;
        labelEl.style.fontWeight = '700';
        labelEl.style.fontSize = '12px';
        L.marker([activeCircle.lat, activeCircle.lng], { icon: dotIcon }).bindPopup(labelEl).addTo(group);
      }

      // Render small transit station markers when zoomed in around Bangkok (>= 11)
      if (zoomLevel >= 11 && transitStations.length > 0) {
        for (const st of transitStations) {
          const stIcon = L.divIcon({
            className: '',
            html: `<div style="width:9px;height:9px;border-radius:2px;background:${escapeHtml(st.line_color)};border:1.5px solid #fff;box-shadow:0 1px 4px rgba(0,0,0,0.3);transform:translate(-50%,-50%);"></div>`,
            iconSize: [1, 1],
            iconAnchor: [0, 0],
          });
          const popupEl = document.createElement('div');
          popupEl.style.fontSize = '12px';
          const title = document.createElement('strong');
          title.textContent = locale === 'th' ? st.name_th : st.name_en;
          const sub = document.createElement('div');
          sub.textContent = st.line_name;
          sub.style.color = st.line_color;
          sub.style.fontWeight = '600';
          popupEl.appendChild(title);
          popupEl.appendChild(sub);
          L.marker([st.latitude, st.longitude], { icon: stIcon }).bindPopup(popupEl).addTo(group);
        }
      }

      const validProps = properties.filter((p) => Number.isFinite(p.latitude) && Number.isFinite(p.longitude));
      const clusters = buildGridClusters(validProps, zoomLevel);

      for (const bucket of clusters) {
        const centerLat = bucket.latSum / bucket.items.length;
        const centerLng = bucket.lngSum / bucket.items.length;

        if (bucket.items.length > 1) {
          const count = bucket.items.length;
          const clusterIcon = L.divIcon({
            className: '',
            html: `<div style="width:38px;height:38px;border-radius:999px;background:#14428a;color:#fff;font-weight:800;font-size:13px;display:flex;align-items:center;justify-content:center;border:3px solid #fff;box-shadow:0 4px 14px rgba(20,66,138,0.45);transform:translate(-50%,-50%);">${count}</div>`,
            iconSize: [1, 1],
            iconAnchor: [0, 0],
          });
          const marker = L.marker([centerLat, centerLng], { icon: clusterIcon });
          marker.on('click', () => {
            map.setView([centerLat, centerLng], Math.min(15, map.getZoom() + 3));
          });
          marker.addTo(group);
          continue;
        }

        const p = bucket.items[0];
        const isRent = p.listing_intent === 'rent';
        const priceLabel = `${formatPriceCompact(p.price, currency, exchangeRates.rates)}${isRent ? getRentSuffix(locale) : ''}`;
        const bg = isRent ? '#0f766e' : '#14428a';
        const icon = L.divIcon({
          className: '',
          html: `<div style="background:${bg};color:#fff;font-weight:700;font-size:11px;padding:4px 8px;border-radius:999px;border:2px solid #fff;box-shadow:0 3px 10px rgba(0,0,0,0.3);white-space:nowrap;transform:translate(-50%,-50%);">${escapeHtml(priceLabel)}</div>`,
          iconSize: [1, 1],
          iconAnchor: [0, 0],
        });

        // Build popup strictly with safe DOM nodes (no HTML string interpolation).
        const popupEl = document.createElement('div');
        popupEl.style.width = '200px';
        popupEl.style.fontFamily = 'inherit';

        const imgEl = document.createElement('img');
        imgEl.src = resolveImageUrl(
          p.first_image || p.outside_images?.[0]?.thumbnail || p.outside_images?.[0]?.original
        );
        imgEl.alt = p.name;
        imgEl.style.width = '100%';
        imgEl.style.height = '105px';
        imgEl.style.objectFit = 'cover';
        imgEl.style.borderRadius = '8px';
        imgEl.style.marginBottom = '6px';
        popupEl.appendChild(imgEl);

        const titleEl = document.createElement('div');
        titleEl.textContent = p.name;
        titleEl.style.fontWeight = '700';
        titleEl.style.fontSize = '13px';
        titleEl.style.marginBottom = '2px';
        titleEl.style.color = '#0f172a';
        popupEl.appendChild(titleEl);

        const priceEl = document.createElement('div');
        priceEl.textContent = priceLabel;
        priceEl.style.fontWeight = '700';
        priceEl.style.color = bg;
        priceEl.style.marginBottom = '6px';
        popupEl.appendChild(priceEl);

        const linkEl = document.createElement('a');
        linkEl.href = `/properties/${encodeURIComponent(p.slug)}`;
        linkEl.textContent = dict.exploreListings;
        linkEl.style.display = 'inline-block';
        linkEl.style.padding = '4px 10px';
        linkEl.style.background = bg;
        linkEl.style.color = '#fff';
        linkEl.style.borderRadius = '6px';
        linkEl.style.textDecoration = 'none';
        linkEl.style.fontSize = '12px';
        popupEl.appendChild(linkEl);

        L.marker([p.latitude, p.longitude], { icon }).bindPopup(popupEl).addTo(group);
      }
    })();

    return () => {
      active = false;
    };
  }, [properties, currency, locale, exchangeRates.rates, dict.exploreListings, zoomLevel, activeCircle, transitStations]);

  // Fit bounds when properties or activeCircle changes (not on every zoom tick)
  useEffect(() => {
    let cancelled = false;
    (async () => {
      const L = await import('leaflet');
      if (cancelled || !mapRef.current) return;
      const map = mapRef.current;
      if (activeCircle && Number.isFinite(activeCircle.lat) && Number.isFinite(activeCircle.lng)) {
        map.setView([activeCircle.lat, activeCircle.lng], activeCircle.radiusKm <= 2 ? 14 : 12);
        return;
      }
      const coords = properties
        .filter((p) => Number.isFinite(p.latitude) && Number.isFinite(p.longitude))
        .map((p): [number, number] => [p.latitude, p.longitude]);
      if (coords.length === 1) {
        map.setView(coords[0], 13);
      } else if (coords.length > 1) {
        map.fitBounds(L.latLngBounds(coords), { padding: [40, 40], maxZoom: 13 });
      }
    })();
    return () => {
      cancelled = true;
    };
  }, [properties, activeCircle?.lat, activeCircle?.lng, activeCircle?.radiusKm]);

  useEffect(() => {
    return () => {
      mapRef.current?.remove();
      mapRef.current = null;
      layerGroupRef.current = null;
    };
  }, []);

  const handleSearchArea = () => {
    const map = mapRef.current;
    if (!map || !onSearchArea) return;
    const b = map.getBounds();
    onSearchArea({
      minLat: Number(b.getSouth().toFixed(5)),
      maxLat: Number(b.getNorth().toFixed(5)),
      minLng: Number(b.getWest().toFixed(5)),
      maxLng: Number(b.getEast().toFixed(5)),
    });
  };

  const handleSearchRadius = () => {
    const map = mapRef.current;
    if (!map || !onSearchRadius) return;
    const c = map.getCenter();
    onSearchRadius({
      centerLat: Number(c.lat.toFixed(5)),
      centerLng: Number(c.lng.toFixed(5)),
      radiusKm,
    });
  };

  return (
    <div style={{ position: 'relative', width: '100%' }}>
      <div
        ref={containerRef}
        style={{
          width: '100%',
          height: `${height}px`,
          borderRadius: '14px',
          overflow: 'hidden',
          border: '1px solid var(--border)',
        }}
      />
      {onSearchArea || onSearchRadius ? (
        <div
          style={{
            position: 'absolute',
            top: 12,
            left: '50%',
            transform: 'translateX(-50%)',
            zIndex: 450,
            display: 'flex',
            gap: '0.4rem',
            flexWrap: 'wrap',
            justifyContent: 'center',
            alignItems: 'center',
            background: 'rgba(255,255,255,0.92)',
            padding: '0.3rem 0.45rem',
            borderRadius: '999px',
            boxShadow: '0 4px 14px rgba(0,0,0,0.18)',
          }}
        >
          {onSearchArea ? (
            <button type="button" className="btn btn-primary btn-sm" onClick={handleSearchArea}>
              <Search size={14} />
              <span>{dict.searchThisArea}</span>
            </button>
          ) : null}
          {onSearchRadius ? (
            <>
              <select
                aria-label={dict.transitRadiusLabel}
                value={String(radiusKm)}
                onChange={(e) => setRadiusKm(Number(e.target.value))}
                style={{
                  border: '1px solid #cbd5e1',
                  borderRadius: 999,
                  padding: '0.2rem 0.5rem',
                  fontSize: '0.78rem',
                  background: '#fff',
                  color: '#0f172a',
                }}
              >
                <option value="1">1 km</option>
                <option value="2">2 km</option>
                <option value="3">3 km</option>
                <option value="5">5 km</option>
                <option value="10">10 km</option>
              </select>
              <button type="button" className="btn btn-secondary btn-sm" onClick={handleSearchRadius}>
                <CircleDot size={14} />
                <span>{dict.mapRadiusSearchBtn}</span>
              </button>
            </>
          ) : null}
        </div>
      ) : null}
    </div>
  );
}
