/**
 * Headers that tell the API which visitor a server-side request is for, so its rate limits
 * count per visitor instead of for the whole web server. Off until WEB_PROXY_SECRET is set.
 */
export function clientIpHeaders(incoming: Headers): Record<string, string> {
  const secret = process.env.WEB_PROXY_SECRET?.trim();
  if (!secret) return {};
  // The last entry was added by our own reverse proxy. Earlier ones come from the visitor.
  const ip = incoming.get('x-forwarded-for')?.split(',').pop()?.trim();
  if (!ip) return {};
  return { 'x-bff-client-ip': ip, 'x-bff-secret': secret };
}
