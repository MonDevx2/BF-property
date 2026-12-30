'use client';

import React from 'react';
import Link from 'next/link';
import { ArrowLeft, Printer } from 'lucide-react';
import { useApp } from './AppShell';

export function BrochurePrintBar({ slug }: { slug: string }) {
  const { dict } = useApp();

  return (
    <div
      className="no-print"
      style={{
        display: 'flex',
        justifyContent: 'space-between',
        alignItems: 'center',
        gap: '0.75rem',
        padding: '0.85rem 1.25rem',
        background: 'var(--surface)',
        borderBottom: '1px solid var(--border)',
        marginBottom: '1rem',
        flexWrap: 'wrap',
      }}
    >
      <Link href={`/properties/${encodeURIComponent(slug)}`} className="btn btn-secondary btn-sm">
        <ArrowLeft size={15} /> {dict.brochureBack}
      </Link>
      <button
        type="button"
        className="btn btn-primary btn-sm"
        onClick={() => window.print()}
        data-testid="brochure-print-btn"
      >
        <Printer size={15} /> {dict.brochurePrintBtn}
      </button>
    </div>
  );
}
