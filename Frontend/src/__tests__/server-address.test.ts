import { NextRequest } from 'next/server';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { GET } from '@/app/uploads/[...path]/route';
import { getSiteUrl } from '@/lib/site-url';

const ask = (path: string, headers?: Record<string, string>) =>
  GET(new NextRequest(`http://localhost:3000/uploads/${path}`, { headers }), {
    params: Promise.resolve({ path: path.split('/') }),
  });

afterEach(() => {
  vi.unstubAllGlobals();
  vi.unstubAllEnvs();
});

describe('Photos from the API', () => {
  it('passes a photo and the browser cache questions through', async () => {
    const api = vi.fn(async () => new Response('photo', { headers: { 'content-type': 'image/jpeg', etag: '"1"', 'set-cookie': 'x=1' } }));
    vi.stubGlobal('fetch', api);
    const res = await ask('outside/a-1.jpg', { 'if-none-match': '"0"', cookie: 'bf_access_token=secret' });

    const [url, init] = api.mock.calls[0] as unknown as [string, { headers: Headers }];
    expect(url).toBe('http://localhost:8080/uploads/outside/a-1.jpg');
    expect([...init.headers.keys()]).toEqual(['if-none-match']);
    expect(res.status).toBe(200);
    expect(await res.text()).toBe('photo');
    expect(res.headers.get('content-type')).toBe('image/jpeg');
    expect(res.headers.get('cache-control')).toContain('max-age');
    expect(res.headers.get('set-cookie')).toBeNull();
  });

  it('does not ask the API for anything but a photo', async () => {
    const api = vi.fn();
    vi.stubGlobal('fetch', api);
    for (const path of ['outside', '../api/v1/users', 'outside/../x', 'outside/.env', 'private/a.jpg', 'outside/a/b.jpg', 'outside/a%2Fb.jpg']) {
      expect((await ask(path)).status, path).toBe(404);
    }
    expect(api).not.toHaveBeenCalled();
  });

  it('says 502 and keeps no cache when the API is down', async () => {
    vi.stubGlobal('fetch', vi.fn(async () => { throw new Error('down'); }));
    const res = await ask('outside/a-1.jpg');
    expect(res.status).toBe(502);
    expect(res.headers.get('cache-control')).toBeNull();
  });
});

describe('Site address', () => {
  it('reads SITE_URL while running and drops the last slash', () => {
    expect(getSiteUrl()).toBe('http://localhost:3000');
    vi.stubEnv('SITE_URL', 'https://bf-property.example/');
    expect(getSiteUrl()).toBe('https://bf-property.example');
  });
});
