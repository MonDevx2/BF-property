import { describe, expect, it } from 'vitest';
import { th } from '@/lib/i18n/dictionaries/th';
import { en } from '@/lib/i18n/dictionaries/en';
import { zh } from '@/lib/i18n/dictionaries/zh';
import { normalizeLocale } from '@/lib/i18n';

describe('i18n dictionaries', () => {
  it('keeps identical key sets across th, en, and zh', () => {
    const thKeys = Object.keys(th).sort();
    expect(Object.keys(en).sort()).toEqual(thKeys);
    expect(Object.keys(zh).sort()).toEqual(thKeys);
  });

  it('has no empty translation strings', () => {
    for (const dict of [th, en, zh]) {
      for (const [k, v] of Object.entries(dict)) {
        expect(v.trim().length, `empty key ${k}`).toBeGreaterThan(0);
      }
    }
  });

  it('normalizes unknown locale values to th', () => {
    expect(normalizeLocale('en')).toBe('en');
    expect(normalizeLocale('zh')).toBe('zh');
    expect(normalizeLocale('fr')).toBe('th');
    expect(normalizeLocale(undefined)).toBe('th');
  });
});
