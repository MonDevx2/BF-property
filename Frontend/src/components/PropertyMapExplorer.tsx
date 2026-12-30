'use client';

import React, { useEffect, useRef } from 'react';
import 'leaflet/dist/leaflet.css';
import { Search } from 'lucide-react';
import type { Property } from '@/lib/types';
import { useApp } from './AppShell';
import { formatPriceCompact } from '@/lib/currency';
import { getRentSuffix, resolveImageUrl } from '@/lib/property-helpers';

export interface MapBounds {
  minLat: number;
  maxLat: number;
  minLng: number;
  maxLng: number;
}

interface PropertyMapExplorerProps {
  properties: Property[];
  height?: number;
  onSearchArea?: (bounds: MapBounds) => void;
}

function escapeHtml(raw: string): string {
  return raw
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;')
    .replace(/'/g, '&#39;');
}

export default function PropertyMapExplorer({
  properties,
  height = 520,
  onSearchArea,
}: PropertyMapExplorerProps) {
  const { currency, locale, exchangeRates, dict } = useApp();
  const containerRef = useRef<HTMLDivElement | null>(null);
  const mapRef = useRef<import('leaflet').Map | null>(null);
  const layerGroupRef = useRef<import('leaflet').LayerGroup | null>(null);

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
        mapRef.current = map;
      }

      const group = layerGroupRef.current;
      const map = mapRef.current;
      if (!group || !map) return;
      group.clearLayers();

      const coords: Array<[number, number]> = [];
      for (const p of properties) {
        if (!Number.isFinite(p.latitude) || !Number.isFinite(p.longitude)) continue;
        coords.push([p.latitude, p.longitude]);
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

      if (coords.length === 1) {
        map.setView(coords[0], 13);
      } else if (coords.length > 1) {
        map.fitBounds(L.latLngBounds(coords), { padding: [40, 40], maxZoom: 13 });
      }
    })();

    return () => {
      active = false;
    };
  }, [properties, currency, locale, exchangeRates.rates, dict.exploreListings]);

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
      {onSearchArea ? (
        <button
          type="button"
          className="btn btn-primary btn-sm"
          onClick={handleSearchArea}
          style={{
            position: 'absolute',
            top: 12,
            left: '50%',
            transform: 'translateX(-50%)',
            zIndex: 450,
            boxShadow: '0 4px 14px rgba(0,0,0,0.2)',
          }}
        >
          <Search size={14} />
          <span>{dict.searchThisArea}</span>
        </button>
      ) : null}
    </div>
  );
}
