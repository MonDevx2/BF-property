import type { Metadata } from 'next';
import { DeleteAccountForm } from '@/components/DeleteAccountForm';
import { TextSections } from '@/components/TextSections';
import { getPreferences } from '@/lib/api-server';
import { getDictionary } from '@/lib/i18n';
import { ACCOUNT_DELETION } from '@/lib/privacy-text';

export const dynamic = 'force-dynamic';

export async function generateMetadata(): Promise<Metadata> {
  const { locale } = await getPreferences();
  return { title: getDictionary(locale).deleteAccountTitle };
}

// Open to everyone, because the app stores link here from outside the app
export default async function DeleteAccountPage() {
  const { locale } = await getPreferences();
  const dict = getDictionary(locale);

  return (
    <div className="container" style={{ maxWidth: 640, paddingBottom: '3rem' }}>
      <div className="page-header">
        <h1 className="page-title">{dict.deleteAccountTitle}</h1>
        <p className="page-subtitle">{dict.deleteAccountHow}</p>
      </div>
      <div className="card" style={{ padding: '1.75rem', display: 'flex', flexDirection: 'column', gap: '1.25rem' }}>
        <TextSections sections={ACCOUNT_DELETION[locale]} />
        <DeleteAccountForm />
      </div>
    </div>
  );
}
