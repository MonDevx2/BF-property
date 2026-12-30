import type { Locale, SearchFiltersState } from './types';

export function getPublicApiBase(): string {
  return (process.env.NEXT_PUBLIC_API_URL || 'http://localhost:8080').replace(/\/$/, '');
}

const FALLBACK_IMAGE = '/images/types/singlehouse.jpg';

export function resolveImageUrl(path: string | null | undefined): string {
  if (!path) return FALLBACK_IMAGE;
  const trimmed = path.trim();
  if (!trimmed || trimmed.length > 500) return FALLBACK_IMAGE;
  if (/[\x00-\x20<>"'\\]/.test(trimmed)) return FALLBACK_IMAGE;

  if (trimmed.startsWith('/uploads/')) {
    const rel = trimmed.slice('/uploads/'.length);
    if (!rel || rel.startsWith('/') || rel.includes('..') || rel.includes('?') || rel.includes('#')) {
      return FALLBACK_IMAGE;
    }
    const parts = rel.split('/');
    if (parts.length !== 2 || !/^(outside|inside|avatars|seed|chat)$/.test(parts[0]) || !/^[a-zA-Z0-9._-]+$/.test(parts[1])) {
      return FALLBACK_IMAGE;
    }
    return trimmed;
  }

  if (trimmed.startsWith('/images/')) {
    if (trimmed.includes('..') || trimmed.startsWith('//')) return FALLBACK_IMAGE;
    return trimmed;
  }

  if (trimmed.startsWith('https://')) {
    try {
      const parsed = new URL(trimmed);
      if (parsed.protocol === 'https:') return trimmed;
    } catch {
      return FALLBACK_IMAGE;
    }
  }

  if (trimmed.startsWith('http://localhost') || trimmed.startsWith('http://127.0.0.1')) {
    try {
      const parsed = new URL(trimmed);
      if (parsed.hostname === 'localhost' || parsed.hostname === '127.0.0.1') {
        return trimmed;
      }
    } catch {
      return FALLBACK_IMAGE;
    }
  }

  return FALLBACK_IMAGE;
}

export function sanitizeInternalLink(link: string | null | undefined): string | null {
  if (!link) return null;
  const trimmed = link.trim();
  if (!trimmed.startsWith('/') || trimmed.startsWith('//')) return null;
  if (trimmed.includes('\\') || /[\r\n\x00-\x1f]/.test(trimmed)) return null;
  return trimmed;
}

export function safeJsonLd(data: unknown): string {
  return JSON.stringify(data)
    .replace(/</g, '\\u003c')
    .replace(/>/g, '\\u003e')
    .replace(/&/g, '\\u0026')
    .replace(/\u2028/g, '\\u2028')
    .replace(/\u2029/g, '\\u2029');
}

const ALLOWED_TOUR_EMBED_HOSTS = new Set([
  'www.youtube-nocookie.com',
  'www.youtube.com',
  'player.vimeo.com',
  'my.matterport.com',
  'kuula.co',
]);

export function isSafeExternalHttps(url: string | null | undefined): string | null {
  if (!url) return null;
  const trimmed = url.trim();
  if (!trimmed || trimmed.length > 500) return null;
  if (/[\x00-\x20<>"'\\]/.test(trimmed)) return null;
  if (!trimmed.startsWith('https://')) return null;
  try {
    const parsed = new URL(trimmed);
    if (parsed.protocol !== 'https:' || !parsed.hostname.includes('.')) return null;
    if (parsed.username || parsed.password) return null;
    return parsed.toString();
  } catch {
    return null;
  }
}

export function getSafeTourEmbedUrl(url: string | null | undefined): string | null {
  const safe = isSafeExternalHttps(url);
  if (!safe) return null;
  try {
    const parsed = new URL(safe);
    const host = parsed.hostname.toLowerCase();

    if (host === 'youtube.com' || host === 'www.youtube.com' || host === 'm.youtube.com') {
      if (parsed.pathname === '/watch') {
        const vid = parsed.searchParams.get('v');
        if (vid && /^[a-zA-Z0-9_-]{6,20}$/.test(vid)) {
          return `https://www.youtube-nocookie.com/embed/${vid}`;
        }
        return null;
      }
      if (parsed.pathname.startsWith('/embed/')) {
        const vid = parsed.pathname.slice('/embed/'.length).split('/')[0];
        if (vid && /^[a-zA-Z0-9_-]{6,20}$/.test(vid)) {
          return `https://www.youtube-nocookie.com/embed/${vid}`;
        }
        return null;
      }
      return null;
    }

    if (host === 'youtu.be') {
      const vid = parsed.pathname.replace(/^\/+/, '').split('/')[0];
      if (vid && /^[a-zA-Z0-9_-]{6,20}$/.test(vid)) {
        return `https://www.youtube-nocookie.com/embed/${vid}`;
      }
      return null;
    }

    if (host === 'vimeo.com' || host === 'www.vimeo.com') {
      const vid = parsed.pathname.replace(/^\/+/, '').split('/')[0];
      if (vid && /^\d{5,15}$/.test(vid)) {
        return `https://player.vimeo.com/video/${vid}`;
      }
      return null;
    }

    if (ALLOWED_TOUR_EMBED_HOSTS.has(host)) {
      return parsed.toString();
    }
    return null;
  } catch {
    return null;
  }
}

export function getPropertyTypeLabel(type: number, locale: Locale): string {
  const map: Record<number, Record<Locale, string>> = {
    1: { th: 'บ้านเดี่ยว', en: 'Single House', zh: '独栋别墅' },
    2: { th: 'ทาวน์เฮาส์', en: 'Townhouse', zh: '联排别墅' },
    3: { th: 'คอนโด', en: 'Condo', zh: '公寓' },
  };
  return map[type]?.[locale] ?? map[1][locale];
}

export function getRentSuffix(locale: Locale): string {
  return locale === 'th' ? '/เดือน' : locale === 'zh' ? '/月' : '/mo';
}

export function getStatusMeta(
  status: number,
  locale: Locale,
  intent: string = 'sale'
): { label: string; variant: 'ready' | 'negotiating' | 'sold' | 'private' } {
  switch (status) {
    case 2:
      return {
        label: locale === 'th' ? 'อยู่ระหว่างเจรจา' : locale === 'zh' ? '洽谈中' : 'Negotiating',
        variant: 'negotiating',
      };
    case 3:
      return {
        label:
          intent === 'rent'
            ? locale === 'th' ? 'มีผู้เช่าแล้ว' : locale === 'zh' ? '已出租' : 'Rented'
            : locale === 'th' ? 'ขายแล้ว' : locale === 'zh' ? '已售出' : 'Sold Out',
        variant: 'sold',
      };
    case 4:
      return {
        label: locale === 'th' ? 'ส่วนตัว' : locale === 'zh' ? '私密' : 'Private',
        variant: 'private',
      };
    default:
      return {
        label:
          intent === 'rent'
            ? locale === 'th' ? 'พร้อมให้เช่า' : locale === 'zh' ? '可出租' : 'For Rent'
            : locale === 'th' ? 'พร้อมขาย' : locale === 'zh' ? '可售' : 'Ready for Sale',
        variant: 'ready',
      };
  }
}

export function getFamilySizeLabel(size: number, locale: Locale): string {
  switch (size) {
    case 2:
      return locale === 'th' ? '5-8 คน' : locale === 'zh' ? '5-8 人' : '5-8 people';
    case 3:
      return locale === 'th' ? 'มากกว่า 8 คน' : locale === 'zh' ? '8 人以上' : '8+ people';
    default:
      return locale === 'th' ? '2-4 คน' : locale === 'zh' ? '2-4 人' : '2-4 people';
  }
}

export function getSizeUnit(propertyType: number, locale: Locale): string {
  if (propertyType === 3) {
    return locale === 'th' ? 'ตร.ม.' : locale === 'zh' ? '平方米' : 'sq.m';
  }
  return locale === 'th' ? 'ตร.ว.' : locale === 'zh' ? '平方哇' : 'sq.wah';
}

export function getGenderLabel(gender: number | null, locale: Locale): string {
  if (gender === 1) return locale === 'th' ? 'หญิง' : locale === 'zh' ? '女' : 'Female';
  if (gender === 2) return locale === 'th' ? 'ชาย' : locale === 'zh' ? '男' : 'Male';
  if (gender === 3) return locale === 'th' ? 'LGBTQ+' : locale === 'zh' ? '多元性别' : 'LGBTQ+';
  return locale === 'th' ? 'ไม่ระบุ' : locale === 'zh' ? '未填写' : 'Not specified';
}

export function buildSearchQuery(filters: SearchFiltersState): string {
  const params = new URLSearchParams();
  Object.entries(filters).forEach(([key, value]) => {
    if (key === 'view') return;
    if (value !== undefined && value !== null && String(value).trim() !== '') {
      params.set(key, String(value).trim());
    }
  });
  return params.toString();
}
