import type { AgentSummary, Locale, Property, SocialShareChannel } from './types';

export interface SocialShareTargets {
  facebook: string;
  line: string;
  x: string;
  whatsapp: string;
  telegram: string;
}

export function isValidShareUrl(url: string): boolean {
  if (!url || url.length > 1000) return false;
  if (/[\x00-\x20<>"\\]/.test(url)) return false;
  try {
    const parsed = new URL(url);
    if (parsed.protocol === 'https:') return true;
    if (
      parsed.protocol === 'http:' &&
      (parsed.hostname === 'localhost' || parsed.hostname === '127.0.0.1')
    ) {
      return true;
    }
    return false;
  } catch {
    return false;
  }
}

export function buildSocialShareUrls(input: {
  url: string;
  title: string;
  caption?: string;
  hashtags?: string[];
}): SocialShareTargets | null {
  if (!isValidShareUrl(input.url)) return null;
  const text = (input.caption || input.title).trim().slice(0, 1200);
  const tagParam = (input.hashtags ?? [])
    .map((t) => t.replace(/^#+/, '').replace(/[^\p{L}\p{N}_]/gu, ''))
    .filter(Boolean)
    .slice(0, 6)
    .join(',');

  const fb = new URL('https://www.facebook.com/sharer/sharer.php');
  fb.searchParams.set('u', input.url);
  if (text) fb.searchParams.set('quote', text.slice(0, 400));

  const line = new URL('https://social-plugins.line.me/lineit/share');
  line.searchParams.set('url', input.url);
  if (text) line.searchParams.set('text', text.slice(0, 400));

  const x = new URL('https://twitter.com/intent/tweet');
  x.searchParams.set('text', input.title.slice(0, 220));
  x.searchParams.set('url', input.url);
  if (tagParam) x.searchParams.set('hashtags', tagParam);

  const wa = new URL('https://wa.me/');
  wa.searchParams.set('text', text.includes(input.url) ? text : `${text}\n${input.url}`);

  const tg = new URL('https://t.me/share/url');
  tg.searchParams.set('url', input.url);
  if (text) tg.searchParams.set('text', text.slice(0, 400));

  return {
    facebook: fb.toString(),
    line: line.toString(),
    x: x.toString(),
    whatsapp: wa.toString(),
    telegram: tg.toString(),
  };
}

export function buildPropertyShareCaption(
  property: Property,
  opts: { formattedPrice: string; url: string; locale: Locale }
): { caption: string; hashtags: string[] } {
  const isRent = property.listing_intent === 'rent';
  const unit = property.property_type === 3 ? (opts.locale === 'th' ? 'ตร.ม.' : 'sq.m') : opts.locale === 'th' ? 'ตร.ว.' : 'sq.wah';
  const location = [property.district, property.province].filter(Boolean).join(', ');
  const intentTag = isRent
    ? opts.locale === 'th'
      ? 'ให้เช่า'
      : opts.locale === 'zh'
        ? '出租'
        : 'ForRent'
    : opts.locale === 'th'
      ? 'ขาย'
      : opts.locale === 'zh'
        ? '出售'
        : 'ForSale';
  const provinceTag = (property.province || '').replace(/\s+/g, '');
  const hashtags = ['BFproperty', intentTag, provinceTag].filter(Boolean);

  if (opts.locale === 'th') {
    const badge = isRent ? '[ให้เช่า]' : '[ประกาศขาย]';
    const specs = `${property.bedrooms} ห้องนอน · ${property.bathrooms} ห้องน้ำ · ${property.property_size} ${unit}`;
    return {
      caption: `${badge} ${property.name}\nราคา: ${opts.formattedPrice}\nทำเล: ${location}\nรายละเอียด: ${specs}\nดูข้อมูลเพิ่มเติม: ${opts.url}\n${hashtags.map((t) => `#${t}`).join(' ')}`,
      hashtags,
    };
  }

  if (opts.locale === 'zh') {
    const badge = isRent ? '[精选出租]' : '[精选出售]';
    const specs = `${property.bedrooms} 卧 · ${property.bathrooms} 卫 · ${property.property_size} ${unit}`;
    return {
      caption: `${badge} ${property.name}\n价格: ${opts.formattedPrice}\n位置: ${location}\n户型: ${specs}\n详情链接: ${opts.url}\n${hashtags.map((t) => `#${t}`).join(' ')}`,
      hashtags,
    };
  }

  const badge = isRent ? '[FOR RENT]' : '[FOR SALE]';
  const specs = `${property.bedrooms} Bed · ${property.bathrooms} Bath · ${property.property_size} ${unit}`;
  return {
    caption: `${badge} ${property.name}\nPrice: ${opts.formattedPrice}\nLocation: ${location}\nSpecs: ${specs}\nView details: ${opts.url}\n${hashtags.map((t) => `#${t}`).join(' ')}`,
    hashtags,
  };
}

export function buildAgentShareCaption(
  agent: AgentSummary,
  opts: { url: string; locale: Locale }
): { caption: string; hashtags: string[] } {
  const hashtags = ['BFproperty', 'VerifiedAgent', 'ThailandRealEstate'];
  const lines: string[] = [];
  if (opts.locale === 'th') {
    lines.push(`${agent.is_verified_agent ? '✅ นายหน้ายืนยันตัวตน' : 'โปรไฟล์นายหน้า'} — ${agent.display_name}`);
    if (agent.agency_name) lines.push(`สังกัด: ${agent.agency_name}`);
    if (agent.license_no) lines.push(`เลขใบอนุญาต: ${agent.license_no}`);
    lines.push(`อัตราการตอบกลับ: ${agent.response_rate}% · ประกาศทั้งหมด ${agent.listing_count} รายการ`);
    lines.push(`ดูบัตรรับรองและประกาศ: ${opts.url}`);
  } else if (opts.locale === 'zh') {
    lines.push(`${agent.is_verified_agent ? '✅ 认证经纪人' : '经纪人主页'} — ${agent.display_name}`);
    if (agent.agency_name) lines.push(`所属机构: ${agent.agency_name}`);
    if (agent.license_no) lines.push(`执业编号: ${agent.license_no}`);
    lines.push(`回复率: ${agent.response_rate}% · 房源数量 ${agent.listing_count}`);
    lines.push(`查看证书与房源: ${opts.url}`);
  } else {
    lines.push(`${agent.is_verified_agent ? '✅ Verified Agent' : 'Agent Profile'} — ${agent.display_name}`);
    if (agent.agency_name) lines.push(`Agency: ${agent.agency_name}`);
    if (agent.license_no) lines.push(`License: ${agent.license_no}`);
    lines.push(`Response Rate: ${agent.response_rate}% · ${agent.listing_count} active listings`);
    lines.push(`View certificate & listings: ${opts.url}`);
  }
  lines.push(hashtags.map((t) => `#${t}`).join(' '));
  return { caption: lines.join('\n'), hashtags };
}

export const SOCIAL_CHANNEL_META: Array<{
  key: Exclude<SocialShareChannel, 'copy_link' | 'copy_caption' | 'download_card' | 'native'>;
  label: string;
  color: string;
  short: string;
}> = [
  { key: 'line', label: 'LINE', color: '#06C755', short: 'LINE' },
  { key: 'facebook', label: 'Facebook', color: '#1877F2', short: 'FB' },
  { key: 'x', label: 'X', color: '#0F1419', short: 'X' },
  { key: 'whatsapp', label: 'WhatsApp', color: '#25D366', short: 'WA' },
  { key: 'telegram', label: 'Telegram', color: '#229ED9', short: 'TG' },
];
