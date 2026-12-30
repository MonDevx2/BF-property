import Link from 'next/link';
import { getPreferences } from '@/lib/api-server';
import { getDictionary } from '@/lib/i18n';

export default async function NotFound() {
  const { locale } = await getPreferences();
  const dict = getDictionary(locale);

  return (
    <div className="container" style={{ padding: '5rem 1.25rem', textAlign: 'center' }}>
      <img
        src="/images/illustrations/undraw_page_not_found_su7k.svg"
        alt="404"
        style={{ maxWidth: 320, margin: '0 auto 1.5rem' }}
      />
      <h1 style={{ margin: '0 0 0.5rem' }}>{dict.notFoundTitle}</h1>
      <p style={{ color: 'var(--text-muted)', marginBottom: '1.5rem' }}>{dict.notFoundDesc}</p>
      <Link href="/" className="btn btn-primary">
        {dict.backHome}
      </Link>
    </div>
  );
}
