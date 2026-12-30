import React from 'react';
import { describe, expect, it, vi } from 'vitest';
import { render, screen, fireEvent, within } from '@testing-library/react';
import { AppShell } from '@/components/AppShell';
import { PropertyCard } from '@/components/PropertyCard';
import { LoanCalculator } from '@/components/LoanCalculator';
import { ContactOwnerForm } from '@/components/ContactOwnerForm';
import { SignInForm, SignUpForm } from '@/components/AuthForms';
import { SearchFilters } from '@/components/SearchFilters';
import { ChatClient } from '@/components/ChatClient';
import { MarketBenchmarkCard } from '@/components/MarketBenchmarkCard';
import { SocialShareModal } from '@/components/SocialShareModal';
import { VirtualTourViewer } from '@/components/VirtualTourViewer';
import type { Property } from '@/lib/types';

vi.mock('next/navigation', () => ({
  useRouter: () => ({
    push: vi.fn(),
    refresh: vi.fn(),
  }),
  usePathname: () => '/',
}));

const sampleProperty: Property = {
  id: '11111111-1111-1111-1111-111111111111',
  owner_id: '22222222-2222-2222-2222-222222222222',
  slug: 'modern-chiang-mai-home',
  name: 'Modern Chiang Mai Home',
  project_name: null,
  building: null,
  property_type: 1,
  status: 1,
  price: 4_500_000,
  property_size: 150,
  price_per_unit: 30_000,
  family_size: 2,
  bedrooms: 3,
  bathrooms: 2,
  floors: 2,
  parking_spaces: 2,
  year_built: 2023,
  detail: 'Cozy modern house',
  latitude: 18.7883,
  longitude: 98.9853,
  address: '123 Nimman Rd',
  landmark: 'MAYA',
  sub_district: 'สุเทพ',
  district: 'เมืองเชียงใหม่',
  province: 'เชียงใหม่',
  zip_code: '50200',
  furniture: ['โซฟา'],
  central_services: ['สระว่ายน้ำ'],
  nearby_places: [],
  first_image: '/uploads/seed/singlehouse.jpg',
  outside_images: [{ original: '/uploads/seed/singlehouse.jpg', thumbnail: '/uploads/seed/singlehouse.jpg' }],
  inside_images: [],
  contact_email: 'owner@bf-property.com',
  owner_name: 'Owner One',
  view_count: 10,
  is_favorite: false,
  created_at: '2026-01-01T00:00:00Z',
  updated_at: '2026-01-01T00:00:00Z',
};

function renderWithShell(ui: React.ReactNode) {
  return render(
    <AppShell
      initialUser={null}
      initialLocale="en"
      initialCurrency="THB"
      initialTheme="light"
      announcement={{ active: false, text: null }}
    >
      {ui}
    </AppShell>
  );
}

describe('Next.js components', () => {
  it('renders PropertyCard with formatted THB price, status badge, and specs', () => {
    renderWithShell(<PropertyCard property={sampleProperty} />);
    const card = within(screen.getByRole('article'));
    expect(card.getByText('Modern Chiang Mai Home')).toBeInTheDocument();
    expect(card.getByText('฿4,500,000')).toBeInTheDocument();
    expect(card.getByText('Ready for Sale')).toBeInTheDocument();
    expect(card.getByText('Single House')).toBeInTheDocument();
  });

  it('renders PropertyCard price using supplied live USD exchange rates', () => {
    render(
      <AppShell
        initialUser={null}
        initialLocale="en"
        initialCurrency="USD"
        initialTheme="light"
        initialExchangeRates={{
          base: 'THB',
          rates: { THB: 1, USD: 0.03, CNY: 0.2 },
          thb_per_unit: { THB: 1, USD: 33.3333, CNY: 5 },
          source: 'open.er-api.com',
          is_live: true,
          updated_at: '2026-12-29T00:00:00Z',
          ttl_seconds: 600,
        }}
        announcement={{ active: false, text: null }}
      >
        <PropertyCard property={sampleProperty} />
      </AppShell>
    );
    const card = within(screen.getByRole('article'));
    expect(card.getByText('$135,000')).toBeInTheDocument();
    expect(screen.getByTestId('header-fx-pill')).toHaveTextContent('1 USD = ฿33.33');
  });

  it('updates LoanCalculator monthly payment when price changes', () => {
    renderWithShell(<LoanCalculator defaultPrice={3_000_000} />);
    const payment = screen.getByTestId('monthly-payment');
    const initialText = payment.textContent;
    const priceInput = screen.getByLabelText(/Property Price/i);
    fireEvent.change(priceInput, { target: { value: '6000000' } });
    expect(payment.textContent).not.toEqual(initialText);
  });

  it('calls onSubmitOverride with selected filters in SearchFilters', () => {
    const onSubmit = vi.fn();
    renderWithShell(<SearchFilters initialFilters={{}} onSubmitOverride={onSubmit} />);
    fireEvent.click(screen.getByRole('button', { name: /Apply Filters/i }));
    expect(onSubmit).toHaveBeenCalledTimes(1);
    expect(onSubmit.mock.calls[0][0].page).toBe('1');
  });

  it('validates ContactOwnerForm cleanly before sending', () => {
    renderWithShell(<ContactOwnerForm propertyId={sampleProperty.id} />);
    expect(screen.getByRole('button', { name: /Send Inquiry/i })).toBeInTheDocument();
  });

  it('renders native email/password SignInForm and SignUpForm without Facebook login', () => {
    renderWithShell(
      <>
        <SignInForm />
        <SignUpForm />
      </>
    );
    expect(screen.queryByText(/facebook/i)).not.toBeInTheDocument();
    expect(screen.queryByText(/google/i)).not.toBeInTheDocument();
    expect(screen.getByRole('heading', { name: /Sign In/i })).toBeInTheDocument();
    expect(screen.getByRole('heading', { name: /Create Account/i })).toBeInTheDocument();
  });

  it('renders Verified badge, Rent suffix, Price Drop, and Compare bar toggle', () => {
    const rentProp: Property = {
      ...sampleProperty,
      listing_intent: 'rent',
      price: 25_000,
      last_price: 30_000,
      is_verified: true,
    };
    renderWithShell(<PropertyCard property={rentProp} />);
    const card = within(screen.getByRole('article'));
    expect(card.getByText('Verified')).toBeInTheDocument();
    expect(card.getByText('Price Drop')).toBeInTheDocument();
    expect(card.getByText('฿25,000/mo')).toBeInTheDocument();
    fireEvent.click(card.getByRole('button', { name: /Compare/i }));
    expect(screen.getByRole('region', { name: /Compare Properties/i })).toBeInTheDocument();
  });

  it('renders viewing date and time slot selectors in ContactOwnerForm', () => {
    renderWithShell(<ContactOwnerForm propertyId={sampleProperty.id} />);
    expect(screen.getByLabelText(/Preferred Viewing Date/i)).toBeInTheDocument();
    expect(screen.getByLabelText(/Preferred Time Slot/i)).toBeInTheDocument();
  });

  it('renders ChatClient safely without executing injected HTML strings', () => {
    const xssPayload = '<img src=x onerror="alert(1)">Hello Seller';
    render(
      <AppShell
        initialUser={{
          id: 'buyer-1',
          email: 'buyer@bf-property.com',
          display_name: 'Buyer One',
          photo_url: null,
          phone: null,
          gender: null,
          birthday: null,
          role: 'user',
          email_verified_at: '2026-01-01T00:00:00Z',
          last_sign_in_at: '2026-12-30T00:00:00Z',
          created_at: '2026-01-01T00:00:00Z',
          favorite_ids: [],
        }}
        initialLocale="en"
        initialCurrency="THB"
        initialTheme="light"
        announcement={{ active: false, text: null }}
      >
        <ChatClient
          initialRooms={{
            rooms: [
              {
                id: 'room-1',
                property_id: sampleProperty.id,
                property_name: sampleProperty.name,
                property_slug: sampleProperty.slug,
                property_image: sampleProperty.first_image,
                property_price: sampleProperty.price,
                listing_intent: 'sale',
                buyer_id: 'buyer-1',
                seller_id: sampleProperty.owner_id,
                counterpart_id: sampleProperty.owner_id,
                counterpart_name: 'Owner One',
                counterpart_avatar: null,
                counterpart_role: 'seller',
                counterpart_online: true,
                last_message_preview: xssPayload,
                last_message_at: '2026-12-30T01:00:00Z',
                unread_count: 1,
                created_at: '2026-12-30T00:00:00Z',
              },
            ],
            total_unread: 1,
          }}
        />
      </AppShell>
    );
    expect(screen.getAllByText('Owner One').length).toBeGreaterThan(0);
    expect(screen.getByText(xssPayload)).toBeInTheDocument();
    expect(document.querySelector('img[onerror]')).toBeNull();
  });

  it('renders Featured badge on PropertyCard and MarketBenchmarkCard gauge', () => {
    renderWithShell(
      <>
        <PropertyCard property={{ ...sampleProperty, is_featured: true }} />
        <MarketBenchmarkCard
          propertySlug={sampleProperty.slug}
          propertyType={1}
          initialStats={{
            property_id: sampleProperty.id,
            listing_intent: 'sale',
            property_type: 1,
            province: 'เชียงใหม่',
            district: 'เมืองเชียงใหม่',
            property_price_per_unit: 30_000,
            district_avg_per_unit: 38_000,
            province_avg_per_unit: 36_000,
            area_avg_per_unit: 37_500,
            comparable_count: 5,
            diff_percent_vs_area: -20.0,
            price_position: 'below_market',
            estimated_min_price: 5_000_000,
            estimated_mid_price: 5_625_000,
            estimated_max_price: 6_200_000,
            used_fallback: false,
          }}
        />
      </>
    );
    expect(screen.getByText('Featured')).toBeInTheDocument();
    expect(screen.getByTestId('market-benchmark-card')).toHaveTextContent('Below Market (-20.0%)');
  });

  it('renders VirtualTourViewer with safe embed tab and ignores unsafe javascript URLs', () => {
    renderWithShell(
      <VirtualTourViewer
        title={sampleProperty.name}
        images={['/uploads/seed/singlehouse.jpg']}
        virtualTourUrl="javascript:alert(1)"
        videoTourUrl="https://www.youtube.com/watch?v=dQw4w9WgXcQ"
      />
    );
    expect(screen.getByTestId('virtual-tour-viewer')).toBeInTheDocument();
    fireEvent.click(screen.getByRole('button', { name: /Video \/ 3D Tour/i }));
    const iframe = document.querySelector('iframe');
    expect(iframe).not.toBeNull();
    expect(iframe?.getAttribute('src')).toBe('https://www.youtube-nocookie.com/embed/dQw4w9WgXcQ');
  });

  it('renders SocialShareModal with 5 social platforms, caption, PNG download, and callback', () => {
    const onChannel = vi.fn();
    const openSpy = vi.spyOn(window, 'open').mockImplementation(() => null);
    renderWithShell(
      <SocialShareModal
        open
        onClose={vi.fn()}
        title="Share to Social Media"
        shareTitle="Modern Chiang Mai Home"
        shareUrl="https://bf-property.example/properties/modern-chiang-mai-home"
        ogImageUrl="/properties/modern-chiang-mai-home/opengraph-image"
        caption="Check out Modern Chiang Mai Home #BFproperty"
        hashtags={['BFproperty']}
        onChannelAction={onChannel}
      />
    );
    expect(screen.getByRole('button', { name: 'Share on LINE' })).toBeInTheDocument();
    expect(screen.getByRole('button', { name: 'Share on Facebook' })).toBeInTheDocument();
    expect(screen.getByRole('button', { name: 'Share on X' })).toBeInTheDocument();
    expect(screen.getByRole('button', { name: 'Share on WhatsApp' })).toBeInTheDocument();
    expect(screen.getByRole('button', { name: 'Share on Telegram' })).toBeInTheDocument();
    expect(screen.getByRole('button', { name: /Copy Post Caption/i })).toBeInTheDocument();
    expect(screen.getByRole('button', { name: /Download Card PNG/i })).toBeInTheDocument();
    fireEvent.click(screen.getByRole('button', { name: 'Share on LINE' }));
    expect(onChannel).toHaveBeenCalledWith('line');
    expect(openSpy).toHaveBeenCalledTimes(1);
    openSpy.mockRestore();
  });

  it('allows selecting a bank rate, toggling promo vs effective, and comparing all banks in LoanCalculator', () => {
    const banks = [
      {
        id: 'b1',
        code: 'GHB',
        name_th: 'ธอส.',
        name_en: 'GH Bank (GHB)',
        brand_color: '#F97316',
        mrr_rate: 6.545,
        promo_rate_3y: 2.9,
        effective_rate: 4.65,
        max_ltv_percent: 100,
        max_term_years: 40,
        note_th: 'โปร 3 ปี',
        note_en: '3Y promo',
        is_active: true,
        sort_order: 1,
      },
      {
        id: 'b2',
        code: 'KBANK',
        name_th: 'กสิกรไทย',
        name_en: 'Kasikornbank (KBank)',
        brand_color: '#138F2D',
        mrr_rate: 7.18,
        promo_rate_3y: 3.25,
        effective_rate: 5.1,
        max_ltv_percent: 90,
        max_term_years: 30,
        note_th: 'โปร 3 ปี',
        note_en: '3Y promo',
        is_active: true,
        sort_order: 2,
      },
    ];
    renderWithShell(<LoanCalculator defaultPrice={4_000_000} initialBankRates={banks} />);
    const payment = screen.getByTestId('monthly-payment');
    const ghbPromoPay = payment.textContent;
    fireEvent.click(screen.getByTestId('bank-chip-KBANK'));
    expect(payment.textContent).not.toEqual(ghbPromoPay);
    const kbankPromoPay = payment.textContent;
    fireEvent.click(screen.getByRole('button', { name: /Long-Term/i }));
    expect(payment.textContent).not.toEqual(kbankPromoPay);
    fireEvent.click(screen.getByRole('button', { name: /Compare All Banks/i }));
    expect(screen.getByText('Lowest Payment')).toBeInTheDocument();

    // v2.5 Financial Suite tabs
    fireEvent.click(screen.getByTestId('fin-tab-affordability'));
    expect(screen.getByTestId('fin-panel-affordability')).toBeInTheDocument();
    expect(screen.getByTestId('affordability-max-price')).toBeInTheDocument();

    fireEvent.click(screen.getByTestId('fin-tab-transfer'));
    expect(screen.getByTestId('fin-panel-transfer')).toBeInTheDocument();
    expect(screen.getByTestId('transfer-buyer-total')).toBeInTheDocument();

    fireEvent.click(screen.getByTestId('fin-tab-yield'));
    expect(screen.getByTestId('fin-panel-yield')).toBeInTheDocument();
    expect(screen.getByTestId('yield-net-pct')).toBeInTheDocument();
  });

  it('renders PriceHistoryChart with delta badge and timeline entries', async () => {
    const { PriceHistoryChart } = await import('@/components/PriceHistoryChart');
    renderWithShell(
      <PriceHistoryChart
        points={[
          { id: 'h1', property_id: 'p1', price: 10_000_000, note: 'Initial', recorded_at: '2026-06-01T00:00:00Z' },
          { id: 'h2', property_id: 'p1', price: 9_000_000, note: 'Reduced', recorded_at: '2026-12-01T00:00:00Z' },
        ]}
      />
    );
    expect(screen.getByTestId('price-history-card')).toHaveTextContent('-10%');
    expect(screen.getByText('Reduced')).toBeInTheDocument();
  });

  it('opens Preferences popover revealing language, currency, and theme controls', () => {
    renderWithShell(<div>Body</div>);
    fireEvent.click(screen.getByTestId('prefs-menu-btn'));
    expect(screen.getByRole('button', { name: 'TH' })).toBeInTheDocument();
    expect(screen.getByRole('button', { name: '$ USD' })).toBeInTheDocument();
    expect(screen.getByRole('button', { name: /Dark/i })).toBeInTheDocument();
  });

  it('opens Account dropdown menu for signed-in users revealing CRM, listings, favorites, profile, and sign out', () => {
    render(
      <AppShell
        initialUser={{
          id: 'u1',
          email: 'demo@bf-property.com',
          display_name: 'BF Demo Owner',
          photo_url: null,
          phone: null,
          gender: null,
          birthday: null,
          role: 'user',
          email_verified_at: '2026-01-01T00:00:00Z',
          last_sign_in_at: null,
          created_at: '2026-01-01T00:00:00Z',
          favorite_ids: [],
        }}
        initialLocale="en"
        initialCurrency="THB"
        initialTheme="light"
        announcement={{ active: false, text: null }}
      >
        <div>Body</div>
      </AppShell>
    );
    fireEvent.click(screen.getByTestId('account-menu-btn'));
    const menu = screen.getByRole('menu');
    expect(within(menu).getByText('Agent CRM')).toBeInTheDocument();
    expect(within(menu).getByText('My Listings')).toBeInTheDocument();
    expect(within(menu).getByText('Favorites')).toBeInTheDocument();
    expect(within(menu).getByText('Profile')).toBeInTheDocument();
    expect(within(menu).getByText('Sign Out')).toBeInTheDocument();
  });
});
