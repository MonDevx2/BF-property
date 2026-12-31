import { redirect } from 'next/navigation';
import { fetchCurrentUser } from '@/lib/api-server';
import { sanitizeInternalLink } from '@/lib/property-helpers';
import { SignInForm } from '@/components/AuthForms';

export const dynamic = 'force-dynamic';

export default async function SignInPage({ searchParams }: { searchParams: Promise<{ next?: string | string[] }> }) {
  const { next: asked } = await searchParams;
  const next = (typeof asked === 'string' && sanitizeInternalLink(asked)) || '/';
  const user = await fetchCurrentUser();
  if (user) redirect(next);
  return (
    <div style={{ display: 'flex', justifyContent: 'center', padding: '3.5rem 1.25rem' }}>
      <SignInForm next={next} staff={Boolean(process.env.HRM_WEB_URL)} />
    </div>
  );
}
