import type { Locale } from '../types';
import { en } from './dictionaries/en';
import { th, type Dictionary } from './dictionaries/th';
import { zh } from './dictionaries/zh';

const dictionaries: Record<Locale, Dictionary> = { th, en, zh };

export function normalizeLocale(input: string | undefined | null): Locale {
  if (input === 'en' || input === 'zh' || input === 'th') return input;
  return 'th';
}

export function getDictionary(locale: Locale): Dictionary {
  return dictionaries[locale] ?? th;
}

export type { Dictionary };
