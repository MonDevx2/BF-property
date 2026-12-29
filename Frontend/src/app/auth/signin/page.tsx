import { redirect } from 'next/navigation';
import { fetchCurrentUser } from '@/lib/api-server';
import { SignInForm } from '@/components/AuthForms';

export const dynamic = 'force-dynamic';

export default async function SignInPage() {
  const user = await fetchCurrentUser();
  if (user) redirect('/');
  return (
    <div style={{ display: 'flex', justifyContent: 'center', padding: '3.5rem 1.25rem' }}>
      <SignInForm />
    </div>
  );
}
