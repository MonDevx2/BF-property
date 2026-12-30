'use client';

import React, { useMemo, useRef, useState } from 'react';
import { Compass, ExternalLink, Film, RotateCw } from 'lucide-react';
import { getSafeTourEmbedUrl, isSafeExternalHttps, resolveImageUrl } from '@/lib/property-helpers';
import { useApp } from './AppShell';

interface Props {
  title: string;
  images: string[];
  virtualTourUrl?: string | null;
  videoTourUrl?: string | null;
}

export function VirtualTourViewer({ title, images, virtualTourUrl, videoTourUrl }: Props) {
  const { dict } = useApp();
  const safePanorama = useMemo(
    () => (images.length > 0 ? resolveImageUrl(images[0]) : '/images/types/singlehouse.jpg'),
    [images]
  );
  const safeVirtualEmbed = useMemo(() => getSafeTourEmbedUrl(virtualTourUrl), [virtualTourUrl]);
  const safeVideoEmbed = useMemo(() => getSafeTourEmbedUrl(videoTourUrl), [videoTourUrl]);
  const safeExternalTour = useMemo(
    () => isSafeExternalHttps(virtualTourUrl) || isSafeExternalHttps(videoTourUrl),
    [virtualTourUrl, videoTourUrl]
  );
  const embedSrc = safeVirtualEmbed || safeVideoEmbed;

  const [tab, setTab] = useState<'pan' | 'embed'>('pan');
  const [selectedIdx, setSelectedIdx] = useState(0);
  const [panPercent, setPanPercent] = useState(50);
  const dragStartRef = useRef<{ x: number; pan: number } | null>(null);

  const activeImage = images.length > 0 ? resolveImageUrl(images[selectedIdx % images.length]) : safePanorama;

  const handlePointerDown = (e: React.PointerEvent<HTMLDivElement>) => {
    e.currentTarget.setPointerCapture(e.pointerId);
    dragStartRef.current = { x: e.clientX, pan: panPercent };
  };

  const handlePointerMove = (e: React.PointerEvent<HTMLDivElement>) => {
    if (!dragStartRef.current) return;
    const dx = e.clientX - dragStartRef.current.x;
    const next = dragStartRef.current.pan - dx * 0.22;
    setPanPercent(((next % 100) + 100) % 100);
  };

  const handlePointerUp = () => {
    dragStartRef.current = null;
  };

  return (
    <section
      className="card"
      data-testid="virtual-tour-viewer"
      style={{ padding: '1.15rem 1.25rem', display: 'flex', flexDirection: 'column', gap: '0.85rem' }}
    >
      <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', gap: '0.75rem', flexWrap: 'wrap' }}>
        <div style={{ display: 'flex', alignItems: 'center', gap: '0.5rem' }}>
          <Compass size={18} color="var(--primary)" />
          <h3 style={{ margin: 0, fontSize: '1.02rem' }}>{dict.virtualTourTitle}</h3>
        </div>
        <div style={{ display: 'flex', gap: '0.4rem', alignItems: 'center' }}>
          <button
            type="button"
            className={`btn btn-sm ${tab === 'pan' ? 'btn-primary' : 'btn-secondary'}`}
            onClick={() => setTab('pan')}
          >
            <RotateCw size={13} /> {dict.virtualTourTab360}
          </button>
          {embedSrc ? (
            <button
              type="button"
              className={`btn btn-sm ${tab === 'embed' ? 'btn-primary' : 'btn-secondary'}`}
              onClick={() => setTab('embed')}
            >
              <Film size={13} /> {dict.virtualTourTabEmbed}
            </button>
          ) : null}
          {safeExternalTour ? (
            <a
              href={safeExternalTour}
              target="_blank"
              rel="noopener noreferrer"
              className="btn btn-sm btn-ghost"
              title="Open tour in new tab"
            >
              <ExternalLink size={14} />
            </a>
          ) : null}
        </div>
      </div>

      {tab === 'embed' && embedSrc ? (
        <div style={{ position: 'relative', width: '100%', paddingBottom: '56.25%', borderRadius: 12, overflow: 'hidden', background: '#0f172a' }}>
          <iframe
            src={embedSrc}
            title={`${title} virtual tour`}
            sandbox="allow-scripts allow-same-origin allow-presentation"
            referrerPolicy="strict-origin-when-cross-origin"
            allow="fullscreen; xr-spatial-tracking"
            loading="lazy"
            style={{ position: 'absolute', inset: 0, width: '100%', height: '100%', border: 'none' }}
          />
        </div>
      ) : (
        <div style={{ display: 'flex', flexDirection: 'column', gap: '0.55rem' }}>
          <div
            role="img"
            aria-label={`${title} 360 degree panoramic view`}
            onPointerDown={handlePointerDown}
            onPointerMove={handlePointerMove}
            onPointerUp={handlePointerUp}
            onPointerCancel={handlePointerUp}
            style={{
              height: 290,
              borderRadius: 12,
              overflow: 'hidden',
              cursor: 'grab',
              userSelect: 'none',
              position: 'relative',
              backgroundImage: `url("${activeImage}")`,
              backgroundSize: '210% 100%',
              backgroundRepeat: 'repeat-x',
              backgroundPosition: `${panPercent}% center`,
              boxShadow: 'inset 0 0 40px rgba(0,0,0,0.22)',
            }}
          >
            <div
              style={{
                position: 'absolute',
                top: 12,
                left: 12,
                background: 'rgba(15,23,42,0.72)',
                color: '#fff',
                padding: '0.28rem 0.65rem',
                borderRadius: 999,
                fontSize: '0.75rem',
                display: 'inline-flex',
                alignItems: 'center',
                gap: 5,
                backdropFilter: 'blur(6px)',
              }}
            >
              <RotateCw size={12} /> 360° · {Math.round((panPercent / 100) * 360)}°
            </div>
            <div
              style={{
                position: 'absolute',
                bottom: 10,
                left: '50%',
                transform: 'translateX(-50%)',
                background: 'rgba(15,23,42,0.68)',
                color: '#f8fafc',
                padding: '0.25rem 0.75rem',
                borderRadius: 999,
                fontSize: '0.74rem',
              }}
            >
              {dict.virtualTourDragHint}
            </div>
          </div>

          {images.length > 1 ? (
            <div style={{ display: 'flex', gap: '0.45rem', overflowX: 'auto', paddingBottom: 2 }}>
              {images.slice(0, 6).map((img, i) => (
                <button
                  key={`${img}-${i}`}
                  type="button"
                  onClick={() => {
                    setSelectedIdx(i);
                    setPanPercent(50);
                  }}
                  style={{
                    border: i === selectedIdx ? '2px solid var(--primary)' : '1px solid var(--border)',
                    borderRadius: 8,
                    padding: 0,
                    overflow: 'hidden',
                    cursor: 'pointer',
                    flexShrink: 0,
                    width: 72,
                    height: 46,
                    background: 'transparent',
                  }}
                >
                  <img
                    src={resolveImageUrl(img)}
                    alt=""
                    style={{ width: '100%', height: '100%', objectFit: 'cover', display: 'block' }}
                  />
                </button>
              ))}
            </div>
          ) : null}
        </div>
      )}
    </section>
  );
}
