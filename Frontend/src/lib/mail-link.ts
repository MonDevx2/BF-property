/**
 * Reads the secret part of a link from one of our mails, like #token=..., and takes it out of the
 * address bar, so that it does not stay in the history or in a screenshot.
 */
export function takeFromHash(name: string): string | null {
  const value = new URLSearchParams(window.location.hash.slice(1)).get(name);
  if (value) window.history.replaceState(null, '', window.location.pathname + window.location.search);
  return value;
}
