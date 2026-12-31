import type { Metadata } from 'next';
import { VerifyEmailCard } from '@/components/MailLinks';

export const metadata: Metadata = { robots: { index: false } };

export default function VerifyEmailPage() {
  return (
    <div style={{ display: 'flex', justifyContent: 'center', padding: '3.5rem 1.25rem' }}>
      <VerifyEmailCard />
    </div>
  );
}
