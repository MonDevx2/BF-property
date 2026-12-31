'use client';

import React from 'react';
import { BellRing } from 'lucide-react';
import { usePushAlerts } from '@/lib/push-alerts';
import { useApp } from './AppShell';

export function PushToggle() {
  const { user, dict, toast } = useApp();
  const { state, busy, toggle } = usePushAlerts(user?.id);
  if (!user || state === 'loading') return null;

  const onPress = async () => {
    const change = await toggle();
    if (change === 'on') toast(dict.chatPushEnabled, 'success');
    else if (change === 'off') toast(dict.chatPushDisabled, 'info');
    else toast(change === 'blocked' ? dict.pushBlocked : dict.contactError, 'error');
  };

  return (
    <div className="card" style={{ padding: '1rem', marginBottom: '1.25rem', display: 'flex', gap: '0.85rem', alignItems: 'center', flexWrap: 'wrap' }}>
      <BellRing size={20} color="var(--primary)" aria-hidden />
      <div style={{ flex: 1, minWidth: 200 }}>
        <div style={{ fontWeight: 700 }}>{dict.pushTitle}</div>
        <div style={{ fontSize: '0.88rem', color: 'var(--text-muted)' }}>
          {state === 'unsupported' ? dict.pushUnsupported : dict.pushDesc}
        </div>
      </div>
      {state === 'unsupported' ? null : (
        <button
          type="button"
          className={`btn btn-sm ${state === 'on' ? 'btn-secondary' : 'btn-primary'}`}
          disabled={busy}
          onClick={() => void onPress()}
        >
          {state === 'on' ? dict.pushTurnOff : dict.pushTurnOn}
        </button>
      )}
    </div>
  );
}
