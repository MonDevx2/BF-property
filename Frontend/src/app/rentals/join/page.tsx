import type { Metadata } from 'next';
import { RentalJoinCard } from '@/components/RentalJoinCard';

export const metadata: Metadata = { robots: { index: false } };

export default function RentalJoinPage() {
  return (
    <div style={{ display: 'flex', justifyContent: 'center', padding: '3.5rem 1.25rem' }}>
      <RentalJoinCard />
    </div>
  );
}
