import React from 'react';
import { buildQrSvgPath, encodeQrMatrix } from '@/lib/qr-svg';

export function QrCode({ text, label }: { text: string; label: string }) {
  const { path, viewSize } = buildQrSvgPath(encodeQrMatrix(text), 4);
  return (
    <div
      style={{
        alignSelf: 'center',
        width: 220,
        padding: '0.5rem',
        borderRadius: 'var(--radius-md)',
        background: '#ffffff',
        border: '1px solid var(--border)',
      }}
    >
      <svg viewBox={`0 0 ${viewSize} ${viewSize}`} role="img" aria-label={label} shapeRendering="crispEdges" style={{ display: 'block', width: '100%' }}>
        <path d={path} fill="#000000" />
      </svg>
    </div>
  );
}
