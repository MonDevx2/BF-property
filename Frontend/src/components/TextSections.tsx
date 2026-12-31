import React from 'react';
import type { TextSection } from '@/lib/privacy-text';

export function TextSections({ sections }: { sections: TextSection[] }) {
  return (
    <>
      {sections.map((s) => (
        <section key={s.title}>
          <h2 style={{ margin: '0 0 0.4rem', fontSize: '1.1rem' }}>{s.title}</h2>
          {s.body ? <p style={{ margin: 0, color: 'var(--text-muted)', lineHeight: 1.7 }}>{s.body}</p> : null}
          {s.items ? (
            <ul style={{ margin: 0, paddingLeft: '1.2rem', color: 'var(--text-muted)', lineHeight: 1.7 }}>
              {s.items.map((item) => (
                <li key={item}>{item}</li>
              ))}
            </ul>
          ) : null}
        </section>
      ))}
    </>
  );
}
