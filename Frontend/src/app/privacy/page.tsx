import type { Metadata } from 'next';
import Link from 'next/link';
import { TextSections } from '@/components/TextSections';
import { getPreferences } from '@/lib/api-server';
import { getDictionary } from '@/lib/i18n';
import { PRIVACY } from '@/lib/privacy-text';

export const dynamic = 'force-dynamic';

export async function generateMetadata(): Promise<Metadata> {
  const { locale } = await getPreferences();
  return { title: getDictionary(locale).privacyTitle };
}

export default async function PrivacyPage() {
  const { locale } = await getPreferences();
  const dict = getDictionary(locale);

  return (
    <div className="container" style={{ maxWidth: 820, paddingBottom: '3rem' }}>
      <div className="page-header">
        <h1 className="page-title">{dict.privacyTitle}</h1>
        <p className="page-subtitle">{PRIVACY[locale].updated}</p>
      </div>
      <div className="card" style={{ padding: '2rem', display: 'flex', flexDirection: 'column', gap: '1.25rem' }}>
        <TextSections sections={PRIVACY[locale].sections} />
        <Link href="/account/delete">{dict.deleteAccountTitle}</Link>
      </div>
    </div>
  );
}
