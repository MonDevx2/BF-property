'use client';

import React, { useEffect, useRef } from 'react';
import 'leaflet/dist/leaflet.css';

interface LeafletMapProps {
  latitude: number;
  longitude: number;
  interactive?: boolean;
  height?: number;
  onChange?: (lat: number, lng: number) => void;
}

export default function LeafletMap({
  latitude,
  longitude,
  interactive = false,
  height = 320,
  onChange,
}: LeafletMapProps) {
  const containerRef = useRef<HTMLDivElement | null>(null);
  const mapRef = useRef<import('leaflet').Map | null>(null);
  const markerRef = useRef<import('leaflet').Marker | null>(null);

  useEffect(() => {
    let active = true;
    (async () => {
      const L = await import('leaflet');
      if (!active || !containerRef.current) return;

      const icon = L.divIcon({
        className: '',
        html: '<div style="width:20px;height:20px;border-radius:50%;background:#14428a;border:3px solid #fff;box-shadow:0 2px 8px rgba(0,0,0,0.35);"></div>',
        iconSize: [20, 20],
        iconAnchor: [10, 10],
      });

      if (!mapRef.current) {
        const map = L.map(containerRef.current).setView([latitude, longitude], 14);
        L.tileLayer('https://tile.openstreetmap.org/{z}/{x}/{y}.png', {
          attribution: '&copy; OpenStreetMap contributors',
          maxZoom: 19,
        }).addTo(map);

        const marker = L.marker([latitude, longitude], {
          icon,
          draggable: interactive,
        }).addTo(map);

        if (interactive && onChange) {
          marker.on('dragend', () => {
            const pos = marker.getLatLng();
            onChange(Number(pos.lat.toFixed(6)), Number(pos.lng.toFixed(6)));
          });
          map.on('click', (e) => {
            marker.setLatLng(e.latlng);
            onChange(Number(e.latlng.lat.toFixed(6)), Number(e.latlng.lng.toFixed(6)));
          });
        }

        mapRef.current = map;
        markerRef.current = marker;
      } else {
        mapRef.current.setView([latitude, longitude]);
        markerRef.current?.setLatLng([latitude, longitude]);
      }
    })();

    return () => {
      active = false;
    };
  }, [latitude, longitude, interactive, onChange]);

  useEffect(() => {
    return () => {
      mapRef.current?.remove();
      mapRef.current = null;
      markerRef.current = null;
    };
  }, []);

  return (
    <div
      ref={containerRef}
      style={{
        width: '100%',
        height: `${height}px`,
        borderRadius: '12px',
        overflow: 'hidden',
        border: '1px solid var(--border)',
      }}
    />
  );
}
