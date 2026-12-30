'use client';

import React, { useEffect, useState } from 'react';
import { BarChart3, TrendingDown, TrendingUp } from 'lucide-react';
import type { MarketStatsResponse } from '@/lib/types';
import { apiProxy } from '@/lib/api-client';
import { useApp } from './AppShell';
import { getSizeUnit } from '@/lib/property-helpers';

interface Props {
  propertySlug: string;
  propertyType: number;
  initialStats?: MarketStatsResponse | null;
}

export function MarketBenchmarkCard({ propertySlug, propertyType, initialStats = null }: Props) {
  const { locale, dict, formatMoney } = useApp();
  const [stats, setStats] = useState<MarketStatsResponse | null>(initialStats);
  const [loading, setLoading] = useState(!initialStats);

  useEffect(() => {
    if (initialStats) {
      setStats(initialStats);
      setLoading(false);
      return;
    }
    let alive = true;
    setLoading(true);
    apiProxy<{ data: MarketStatsResponse }>(
      `properties/${encodeURIComponent(propertySlug)}/market-stats`
    )
      .then((res) => {
        if (alive && res?.data) setStats(res.data);
      })
      .catch(() => {
        if (alive) setStats(null);
      })
      .finally(() => {
        if (alive) setLoading(false);
      });
    return () => {
      alive = false;
    };
  }, [propertySlug, initialStats]);

  if (loading) {
    return (
      <div className="card" style={{ padding: '1rem 1.25rem', color: 'var(--text-muted)', fontSize: '0.88rem' }}>
        {dict.marketBenchmarkTitle}...
      </div>
    );
  }
  if (!stats) return null;

  const unit = getSizeUnit(propertyType, locale);
  const minUnit = stats.area_avg_per_unit * 0.7;
  const maxUnit = stats.area_avg_per_unit * 1.3;
  const span = Math.max(1, maxUnit - minUnit);
  const clampedRatio = Math.min(1, Math.max(0, (stats.property_price_per_unit - minUnit) / span));
  const avgRatio = 0.5;
  const isBelow = stats.price_position === 'below_market';
  const isAbove = stats.price_position === 'above_market';
  const badgeColor = isBelow ? '#059669' : isAbove ? '#d97706' : '#2563eb';
  const badgeText = isBelow
    ? dict.marketBelowAvg
    : isAbove
      ? dict.marketAboveAvg
      : dict.marketAtAvg;
  const sign = stats.diff_percent_vs_area > 0 ? '+' : '';
  const scope = stats.used_fallback
    ? (locale === 'th' ? 'ค่ามาตรฐาน' : locale === 'zh' ? '参考基准' : 'benchmark')
    : stats.district || stats.province;

  return (
    <section
      className="card"
      data-testid="market-benchmark-card"
      style={{ padding: '1.15rem 1.25rem', display: 'flex', flexDirection: 'column', gap: '0.9rem' }}
    >
      <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', gap: '0.75rem', flexWrap: 'wrap' }}>
        <div style={{ display: 'flex', alignItems: 'center', gap: '0.5rem' }}>
          <BarChart3 size={18} color="var(--primary)" />
          <h3 style={{ margin: 0, fontSize: '1.02rem' }}>{dict.marketBenchmarkTitle}</h3>
        </div>
        <span
          className="badge"
          style={{
            background: badgeColor,
            color: '#fff',
            display: 'inline-flex',
            alignItems: 'center',
            gap: 4,
            fontSize: '0.76rem',
          }}
        >
          {isBelow ? <TrendingDown size={12} /> : isAbove ? <TrendingUp size={12} /> : null}
          {badgeText} ({sign}
          {stats.diff_percent_vs_area.toFixed(1)}%)
        </span>
      </div>

      <div style={{ position: 'relative', paddingTop: '0.75rem', paddingBottom: '0.5rem' }}>
        <div
          style={{
            height: 10,
            borderRadius: 999,
            background: 'linear-gradient(90deg, #10b981 0%, #3b82f6 50%, #f59e0b 100%)',
            position: 'relative',
          }}
        >
          <div
            title={`${dict.marketAvgPrice}: ${formatMoney(stats.area_avg_per_unit)}/${unit}`}
            style={{
              position: 'absolute',
              left: `${avgRatio * 100}%`,
              top: -4,
              width: 2,
              height: 18,
              background: 'var(--text)',
              transform: 'translateX(-50%)',
              opacity: 0.75,
            }}
          />
          <div
            title={`${formatMoney(stats.property_price_per_unit)}/${unit}`}
            style={{
              position: 'absolute',
              left: `${clampedRatio * 100}%`,
              top: -5,
              width: 20,
              height: 20,
              borderRadius: '50%',
              background: '#fff',
              border: `3px solid ${badgeColor}`,
              transform: 'translateX(-50%)',
              boxShadow: '0 2px 6px rgba(0,0,0,0.2)',
            }}
          />
        </div>
        <div style={{ display: 'flex', justifyContent: 'space-between', marginTop: 8, fontSize: '0.75rem', color: 'var(--text-muted)' }}>
          <span>{formatMoney(minUnit)}/{unit}</span>
          <span>
            {dict.marketSamples} {stats.comparable_count} ({scope})
          </span>
          <span>{formatMoney(maxUnit)}/{unit}</span>
        </div>
      </div>

      <div style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fit, minmax(150px, 1fr))', gap: '0.75rem' }}>
        <div style={{ background: 'var(--surface-alt)', borderRadius: 10, padding: '0.65rem 0.8rem' }}>
          <div style={{ fontSize: '0.75rem', color: 'var(--text-muted)' }}>{dict.marketAvgPrice}</div>
          <div style={{ fontWeight: 700, fontSize: '0.96rem' }}>
            {formatMoney(stats.area_avg_per_unit)}/{unit}
          </div>
        </div>
        <div style={{ background: 'var(--surface-alt)', borderRadius: 10, padding: '0.65rem 0.8rem' }}>
          <div style={{ fontSize: '0.75rem', color: 'var(--text-muted)' }}>{dict.marketMedianPrice}</div>
          <div style={{ fontWeight: 700, fontSize: '0.96rem' }}>
            {formatMoney(stats.province_avg_per_unit)}/{unit}
          </div>
        </div>
        <div style={{ background: 'var(--surface-alt)', borderRadius: 10, padding: '0.65rem 0.8rem' }}>
          <div style={{ fontSize: '0.75rem', color: 'var(--text-muted)' }}>{dict.marketFairRange}</div>
          <div style={{ fontWeight: 700, fontSize: '0.9rem' }}>
            {formatMoney(stats.estimated_min_price)} – {formatMoney(stats.estimated_max_price)}
          </div>
        </div>
      </div>
    </section>
  );
}
