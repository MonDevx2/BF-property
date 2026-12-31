import { redirect } from 'next/navigation';
import { fetchCurrentUser } from '@/lib/api-server';
import { sanitizeInternalLink } from '@/lib/property-helpers';
import { SignUpForm } from '@/components/AuthForms';

export const dynamic = 'force-dynamic';

export default async function SignUpPage({ searchParams }: { searchParams: Promise<{ next?: string | string[] }> }) {
  const { next: asked } = await searchParams;
  const next = (typeof asked === 'string' && sanitizeInternalLink(asked)) || '/';
  const user = await fetchCurrentUser();
  if (user) redirect(next);
  return (
    <div style={{ display: 'flex', justifyContent: 'center', padding: '3.5rem 1.25rem' }}>
      <SignUpForm next={next} />
    </div>
  );
}
