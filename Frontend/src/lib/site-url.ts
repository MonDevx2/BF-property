/**
 * The address visitors type, without a slash at the end. SITE_URL is read while the server
 * runs. NEXT_PUBLIC_SITE_URL still works, but it is fixed when the web app is built.
 */
export function getSiteUrl(): string {
  const raw = process.env.SITE_URL || process.env.NEXT_PUBLIC_SITE_URL || 'http://localhost:3000';
  return raw.trim().replace(/\/+$/, '');
}
