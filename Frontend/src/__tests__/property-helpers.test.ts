import { describe, expect, it } from 'vitest';
import {
  buildSearchQuery,
  getFamilySizeLabel,
  getPropertyTypeLabel,
  getSizeUnit,
  getStatusMeta,
  resolveImageUrl,
} from '@/lib/property-helpers';
import {
  CENTRAL_SERVICE_OPTIONS,
  FURNITURE_OPTIONS,
  THAI_PROVINCES,
} from '@/lib/provinces';

describe('property helpers & Thai provinces', () => {
  it('contains all 77 unique Thai provinces including Bueng Kan', () => {
    expect(THAI_PROVINCES).toHaveLength(77);
    expect(new Set(THAI_PROVINCES).size).toBe(77);
    expect(THAI_PROVINCES).toContain('บึงกาฬ');
    expect(FURNITURE_OPTIONS).toHaveLength(9);
    expect(CENTRAL_SERVICE_OPTIONS).toHaveLength(5);
  });

  it('returns correct labels, status variants, and units', () => {
    expect(getPropertyTypeLabel(1, 'en')).toBe('Single House');
    expect(getPropertyTypeLabel(3, 'th')).toBe('คอนโด');
    expect(getSizeUnit(3, 'th')).toBe('ตร.ม.');
    expect(getSizeUnit(1, 'en')).toBe('sq.wah');
    expect(getStatusMeta(1, 'en').variant).toBe('ready');
    expect(getStatusMeta(2, 'en').variant).toBe('negotiating');
    expect(getStatusMeta(3, 'en').variant).toBe('sold');
    expect(getStatusMeta(4, 'en').variant).toBe('private');
    expect(getFamilySizeLabel(2, 'en')).toBe('5-8 people');
  });

  it('resolves upload paths and empty image fallbacks', () => {
    expect(resolveImageUrl(null)).toBe('/images/types/singlehouse.jpg');
    expect(resolveImageUrl('/uploads/seed/condo.jpg')).toContain('/uploads/seed/condo.jpg');
    expect(resolveImageUrl('https://cdn.example.com/a.jpg')).toBe('https://cdn.example.com/a.jpg');
  });

  it('builds clean query strings omitting blanks', () => {
    const qs = buildSearchQuery({
      property_type: '1',
      province: 'เชียงใหม่',
      q: '',
      bedrooms: '3',
    });
    expect(qs).toContain('property_type=1');
    expect(qs).toContain('bedrooms=3');
    expect(qs).not.toContain('q=');
  });
});
