import React from 'react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/react';
import { AppShell } from '@/components/AppShell';
import { CrmClient } from '@/components/CrmClient';
import { ReviewQueue } from '@/components/ReviewQueue';
import { isProfessional, isStaff } from '@/lib/roles';
import { th } from '@/lib/i18n/dictionaries/th';
import type { AdminPropertyItem, UserProfile, UserRole } from '@/lib/types';

vi.mock('next/navigation', () => ({
  useRouter: () => ({ push: vi.fn(), refresh: vi.fn() }),
  usePathname: () => '/',
  useSearchParams: () => new URLSearchParams(),
}));

function shell(role: UserRole, children: React.ReactNode) {
  const user = {
    id: 'u1', email: 'me@test', display_name: 'Me', role, photo_url: null, phone: null, gender: null,
    birthday: null, last_sign_in_at: null, created_at: '2026-01-01', favorite_ids: [],
  } as UserProfile;
  return (
    <AppShell
      initialUser={user}
      initialLocale="th"
      initialCurrency="THB"
      initialTheme="light"
      announcement={{ active: false, text: null }}
    >
      {children}
    </AppShell>
  );
}

const item = {
  id: 'p1', slug: 'condo', name: 'Queue Condo', property_type: 3, listing_intent: 'sale', status: 1,
  price: 1000000, province: 'กรุงเทพมหานคร', owner_name: 'Owner', owner_email: 'owner@test',
  owner_role: 'user', owner_email_verified: false, owner_suspended: false, open_reports: 0,
  review_status: 'pending', review_note: null, submitted_at: '2026-12-31T05:00:00.123456Z',
} as AdminPropertyItem;

afterEach(() => {
  cleanup();
  vi.unstubAllGlobals();
});

describe('roles', () => {
  it('separates agents from staff', () => {
    expect(['user', 'agent', 'agency_owner', 'moderator', 'admin'].map((role) => [isProfessional({ role }), isStaff({ role })])).toEqual([
      [false, false], [true, false], [true, false], [false, true], [true, true],
    ]);
    expect(isStaff(null)).toBe(false);
  });

  it('offers a member the way to become an agent instead of adding customers', () => {
    render(shell('user', <CrmClient initialLeads={[]} initialCalendar={[]} myProperties={[]} />));
    expect(screen.getByText(th.crmAgentsOnly)).toBeTruthy();
    expect(screen.queryByText(th.crmAddLead)).toBeNull();
  });
});

describe('ReviewQueue', () => {
  it('approves the version that was read, and needs a note to send a listing back', async () => {
    const sent: Array<Record<string, unknown>> = [];
    vi.stubGlobal('fetch', vi.fn(async (url: string, init?: RequestInit) => {
      if (init?.method === 'PATCH') sent.push(JSON.parse(String(init.body)));
      const list = String(url).includes('status=pending');
      return new Response(JSON.stringify(list ? { data: [item], meta: { total: 1 } } : { data: item }), { status: 200 });
    }));
    render(shell('moderator', <ReviewQueue onCountChange={() => undefined} />));

    fireEvent.click(await screen.findByRole('button', { name: th.reviewApprove }));
    await waitFor(() => expect(sent).toEqual([{ approve: true, submitted_at: item.submitted_at }]));

    await waitFor(() => expect((screen.getByRole('button', { name: th.reviewReject }) as HTMLButtonElement).disabled).toBe(false));
    fireEvent.click(screen.getByRole('button', { name: th.reviewReject }));
    const buttons = screen.getAllByRole('button', { name: th.reviewReject }) as HTMLButtonElement[];
    expect(buttons[1].disabled).toBe(true);
    fireEvent.change(screen.getByLabelText(th.reviewNoteLabel), { target: { value: 'เพิ่มรูป' } });
    fireEvent.click(buttons[1]);
    await waitFor(() => expect(sent[1]).toEqual({ approve: false, note: 'เพิ่มรูป' }));
  });
});
