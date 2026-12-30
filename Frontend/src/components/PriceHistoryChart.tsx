'use client';

import React from 'react';
import { History, TrendingDown, TrendingUp } from 'lucide-react';
import type { PriceHistoryPoint } from '@/lib/types';
import { useApp } from './AppShell';
import { formatPrice } from '@/lib/currency';

export function PriceHistoryChart({ points }: { points: PriceHistoryPoint[] }) {
  const { dict, currency, locale, exchangeRates } = useApp();

  if (!points || points.length === 0) {
    return null;
  }

  const first = points[0];
  const latest = points[points.length - 1];
  const delta = latest.price - first.price;
  const deltaPct = first.price > 0 ? Math.round((delta / first.price) * 1000) / 10 : 0;

  const prices = points.map((p) => p.price);
  const minP = Math.min(...prices);
  const maxP = Math.max(...prices);
  const range = Math.max(1, maxP - minP);

  const width = 560;
  const height = 160;
  const padX = 28;
  const padY = 22;
  const chartW = width - padX * 2;
  const chartH = height - padY * 2;

  const coords = points.map((pt, idx) => {
    const x = points.length === 1 ? width / 2 : padX + (idx / (points.length - 1)) * chartW;
    const y = padY + (1 - (pt.price - minP) / range) * chartH;
    return { x, y, pt };
  });

  const polyline = coords.map((c) => `${c.x.toFixed(1)},${c.y.toFixed(1)}`).join(' ');
  const areaPath =
    coords.length > 1
      ? `M${coords[0].x.toFixed(1)},${(height - padY).toFixed(1)} ` +
        coords.map((c) => `L${c.x.toFixed(1)},${c.y.toFixed(1)}`).join(' ') +
        ` L${coords[coords.length - 1].x.toFixed(1)},${(height - padY).toFixed(1)} Z`
      : '';

  const lineColor = delta < 0 ? '#059669' : delta > 0 ? '#d97706' : '#14428a';

  return (
    <section
      className="card"
      style={{ padding: '1.25rem', display: 'flex', flexDirection: 'column', gap: '0.85rem' }}
      data-testid="price-history-card"
    >
      <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', flexWrap: 'wrap', gap: '0.5rem' }}>
        <h2 style={{ margin: 0, display: 'inline-flex', alignItems: 'center', gap: '0.45rem', fontSize: '1.15rem' }}>
          <History size={18} color="var(--primary)" /> {dict.priceHistoryTitle}
        </h2>
        {points.length > 1 ? (
          <span
            className="badge"
            style={{
              background: delta < 0 ? '#dcfce7' : delta > 0 ? '#fef3c7' : '#e2e8f0',
              color: delta < 0 ? '#166534' : delta > 0 ? '#92400e' : '#334155',
              display: 'inline-flex',
              alignItems: 'center',
              gap: 4,
              fontWeight: 700,
            }}
          >
            {delta < 0 ? <TrendingDown size={13} /> : delta > 0 ? <TrendingUp size={13} /> : null}
            {deltaPct > 0 ? `+${deltaPct}%` : `${deltaPct}%`}
          </span>
        ) : null}
      </div>

      <svg
        viewBox={`0 0 ${width} ${height}`}
        style={{ width: '100%', height: 'auto', maxHeight: 190, display: 'block' }}
        role="img"
        aria-label={dict.priceHistoryTitle}
      >
        <line x1={padX} y1={padY} x2={width - padX} y2={padY} stroke="var(--border)" strokeDasharray="4 4" />
        <line x1={padX} y1={height - padY} x2={width - padX} y2={height - padY} stroke="var(--border)" />
        {areaPath ? <path d={areaPath} fill={lineColor} fillOpacity="0.12" /> : null}
        {coords.length > 1 ? (
          <polyline fill="none" stroke={lineColor} strokeWidth="3" strokeLinecap="round" strokeLinejoin="round" points={polyline} />
        ) : null}
        {coords.map(({ x, y, pt }) => (
          <g key={pt.id}>
            <circle cx={x} cy={y} r="5" fill="#fff" stroke={lineColor} strokeWidth="2.5" />
          </g>
        ))}
      </svg>

      <div style={{ display: 'flex', flexDirection: 'column', gap: '0.4rem' }}>
        {[...points].reverse().map((pt, idx) => (
          <div
            key={pt.id}
            style={{
              display: 'flex',
              justifyContent: 'space-between',
              alignItems: 'center',
              gap: '0.75rem',
              padding: '0.45rem 0.65rem',
              borderRadius: 8,
              background: idx === 0 ? 'var(--surface-alt)' : 'transparent',
              fontSize: '0.86rem',
            }}
          >
            <div style={{ display: 'flex', flexDirection: 'column' }}>
              <strong>{pt.note || (idx === points.length - 1 ? dict.priceHistoryStart : dict.priceHistoryLatest)}</strong>
              <span style={{ fontSize: '0.76rem', color: 'var(--text-muted)' }}>
                {new Date(pt.recorded_at).toLocaleDateString(locale === 'th' ? 'th-TH' : locale === 'zh' ? 'zh-CN' : 'en-US')}
              </span>
            </div>
            <strong style={{ color: 'var(--primary)' }}>
              {formatPrice(pt.price, currency, locale, exchangeRates.rates)}
            </strong>
          </div>
        ))}
      </div>
    </section>
  );
}
