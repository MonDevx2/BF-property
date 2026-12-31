import type { Metadata } from 'next';
import { StaffSignIn } from '@/components/StaffSignIn';

export const metadata: Metadata = { robots: { index: false } };

export default function StaffSignInPage() {
  return (
    <div style={{ display: 'flex', justifyContent: 'center', padding: '3.5rem 1.25rem' }}>
      <StaffSignIn />
    </div>
  );
}
