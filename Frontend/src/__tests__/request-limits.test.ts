// @vitest-environment node
import { NextRequest } from 'next/server';
import { describe, expect, it } from 'vitest';
import { readBody, readJson } from '@/lib/bff-helpers';

/** A request that does not say how long it is, and counts how much of it was read */
function endless(kilobytes: number) {
  let sent = 0;
  const body = new ReadableStream<Uint8Array>({
    pull(c) {
      if (sent === kilobytes) return c.close();
      sent++;
      c.enqueue(new Uint8Array(1024).fill(97));
    },
  });
  const init = { method: 'POST', body, duplex: 'half' };
  return { req: new NextRequest('http://localhost/x', init as never), sent: () => sent };
}

describe('request limits', () => {
  it('stops reading once a body is over the limit', async () => {
    const { req, sent } = endless(10_000);
    expect(await readBody(req, 4096)).toBeNull();
    expect(sent()).toBeLessThan(10);
  });

  it('gives back a body within the limit unchanged', async () => {
    const { req } = endless(4);
    expect((await readBody(req, 4096))?.byteLength).toBe(4096);
    expect((await readBody(new NextRequest('http://localhost/x', { method: 'POST' }), 10))?.byteLength).toBe(0);
  });

  it('reads small JSON, and nothing else', async () => {
    const post = (body: string) => readJson(new NextRequest('http://localhost/x', { method: 'POST', body }));
    expect(await post('{"lang":"ไทย"}')).toEqual({ lang: 'ไทย' });
    expect(await post('{')).toBeNull();
    expect(await post(JSON.stringify('a'.repeat(20_000)))).toBeNull();
  });
});
