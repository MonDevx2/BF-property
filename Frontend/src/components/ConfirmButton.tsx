'use client';

import React, { useState } from 'react';
import { useApp } from './AppShell';

/** A button that asks once more, for steps that cannot be taken back */
export function ConfirmButton({
  label, question, className = 'btn btn-secondary btn-sm', danger = false, disabled, onConfirm,
}: {
  label: string;
  question: string;
  className?: string;
  danger?: boolean;
  disabled?: boolean;
  onConfirm: () => void;
}) {
  const { dict } = useApp();
  const [asking, setAsking] = useState(false);
  return (
    <>
      <button type="button" className={className} disabled={disabled} onClick={() => setAsking(true)}>
        {label}
      </button>
      {asking ? (
        <div className="modal-backdrop">
          <div className="modal-card" role="dialog" aria-label={label}>
            <p style={{ margin: '0 0 1.25rem' }}>{question}</p>
            <div style={{ display: 'flex', gap: '0.6rem', justifyContent: 'flex-end' }}>
              <button type="button" className="btn btn-secondary btn-sm" onClick={() => setAsking(false)}>
                {dict.cancel}
              </button>
              <button
                type="button"
                className={`btn btn-sm ${danger ? 'btn-danger' : 'btn-primary'}`}
                onClick={() => {
                  setAsking(false);
                  onConfirm();
                }}
              >
                {label}
              </button>
            </div>
          </div>
        </div>
      ) : null}
    </>
  );
}
