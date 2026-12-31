'use client';

import { useCallback, useEffect, useState } from 'react';
import { apiProxy } from './api-client';
import type { ApiResponse, PushSubscriptionItem } from './types';

export type PushState = 'loading' | 'unsupported' | 'off' | 'on';
export type PushChange = 'on' | 'off' | 'blocked' | 'failed';

function isSupported(): boolean {
  return (
    typeof window !== 'undefined' &&
    'serviceWorker' in navigator &&
    'PushManager' in window &&
    'Notification' in window
  );
}

async function currentSubscription(): Promise<PushSubscription | null> {
  if (!isSupported()) return null;
  const worker = await navigator.serviceWorker.getRegistration('/');
  return (await worker?.pushManager.getSubscription()) ?? null;
}

async function deviceFor(endpoint: string): Promise<PushSubscriptionItem | undefined> {
  const res = await apiProxy<ApiResponse<PushSubscriptionItem[]>>('notifications/devices');
  return res.data.find((d) => d.enabled && d.endpoint_or_token === endpoint);
}

async function turnOn(): Promise<PushChange> {
  if ((await Notification.requestPermission()) !== 'granted') return 'blocked';
  await navigator.serviceWorker.register('/sw.js');
  const worker = await navigator.serviceWorker.ready;
  const { data } = await apiProxy<ApiResponse<{ web_public_key: string }>>('notifications/push-config');
  // An address made for another server's key would never work, so always start with a new one
  await (await worker.pushManager.getSubscription())?.unsubscribe();
  const sub = await worker.pushManager.subscribe({
    userVisibleOnly: true,
    applicationServerKey: data.web_public_key,
  });
  const { endpoint, keys } = sub.toJSON();
  try {
    await apiProxy('notifications/devices', {
      method: 'POST',
      body: JSON.stringify({
        platform: 'web',
        endpoint_or_token: endpoint,
        p256dh: keys?.p256dh,
        auth_secret: keys?.auth,
      }),
    });
  } catch (error) {
    await sub.unsubscribe();
    throw error;
  }
  return 'on';
}

/** Also used at sign-out: alerts for this account must not show for the next person here. */
export async function stopAlertsHere(): Promise<void> {
  const sub = await currentSubscription();
  if (!sub) return;
  const device = await deviceFor(sub.endpoint).catch(() => undefined);
  await sub.unsubscribe();
  if (device) await apiProxy(`notifications/devices/${device.id}`, { method: 'DELETE' });
}

/** Whether this browser gets push alerts for the signed-in account, and a switch for it */
export function usePushAlerts(userId: string | undefined) {
  const [state, setState] = useState<PushState>('loading');
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    if (!userId) return;
    if (!isSupported()) {
      setState('unsupported');
      return;
    }
    let left = false;
    currentSubscription()
      .then((sub) => (sub ? deviceFor(sub.endpoint) : undefined))
      .then((device) => !left && setState(device ? 'on' : 'off'))
      .catch(() => !left && setState('off'));
    return () => {
      left = true;
    };
  }, [userId]);

  const toggle = useCallback(async (): Promise<PushChange> => {
    setBusy(true);
    try {
      let change: PushChange = 'off';
      if (state === 'on') await stopAlertsHere();
      else change = await turnOn();
      if (change !== 'blocked') setState(change === 'on' ? 'on' : 'off');
      return change;
    } catch {
      return 'failed';
    } finally {
      setBusy(false);
    }
  }, [state]);

  return { state, busy, toggle };
}
