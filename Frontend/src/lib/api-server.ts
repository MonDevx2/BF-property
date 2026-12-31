import { cache } from 'react';
import { cookies, headers } from 'next/headers';
import type {
  AdminOverview,
  ApiResponse,
  ChatRoomsListResponse,
  CurrencyCode,
  ExchangeRates,
  HotelBooking,
  HotelInfo,
  HotelOffer,
  Locale,
  MyInquiriesResponse,
  NotificationsResponse,
  OwnerAnalytics,
  PaginatedResponse,
  Property,
  RentalBillDetail,
  RentalDetail,
  RentalList,
  SavedSearch,
  SearchFiltersState,
  SystemStatus,
  ThemeMode,
  UserProfile,
} from './types';
import { clientIpHeaders } from './client-ip';
import { DEFAULT_EXCHANGE_RATES } from './currency';
import type { Stay } from './hotel';
import { buildSearchQuery } from './property-helpers';
import { normalizeLocale } from './i18n';

export const API_INTERNAL_BASE = (
  process.env.API_INTERNAL_URL || 'http://localhost:8080/api/v1'
).replace(/\/$/, '');

export async function getPreferences(): Promise<{
  locale: Locale;
  currency: CurrencyCode;
  theme: ThemeMode;
}> {
  const store = await cookies();
  const locale = normalizeLocale(store.get('bf_lang')?.value);
  const rawCurr = store.get('bf_currency')?.value;
  const currency: CurrencyCode =
    rawCurr === 'USD' || rawCurr === 'CNY' || rawCurr === 'THB' ? rawCurr : 'THB';
  const rawTheme = store.get('bf_theme')?.value;
  const theme: ThemeMode = rawTheme === 'dark' ? 'dark' : 'light';
  return { locale, currency, theme };
}

export async function getAccessToken(): Promise<string | null> {
  const store = await cookies();
  return store.get('bf_access_token')?.value ?? null;
}

async function serverFetch<T>(
  path: string,
  options: { auth?: boolean } = {}
): Promise<T | null> {
  const requestHeaders: Record<string, string> = {
    Accept: 'application/json',
    ...clientIpHeaders(await headers()),
  };
  if (options.auth) {
    const token = await getAccessToken();
    if (token) requestHeaders.Authorization = `Bearer ${token}`;
  }
  try {
    const res = await fetch(`${API_INTERNAL_BASE}${path}`, {
      headers: requestHeaders,
      cache: 'no-store',
    });
    if (!res.ok) return null;
    return (await res.json()) as T;
  } catch {
    return null;
  }
}

// The layout and the page both need these two: one visit asks the API once
export const fetchSystemStatus = cache(async (): Promise<SystemStatus> => {
  const res = await serverFetch<ApiResponse<SystemStatus>>('/system/status');
  return (
    res?.data ?? {
      maintenance: false,
      announcement: { active: false, text: null },
      hotels_enabled: false,
    }
  );
});

export const fetchCurrentUser = cache(async (): Promise<UserProfile | null> => {
  const token = await getAccessToken();
  if (!token) return null;
  const res = await serverFetch<ApiResponse<UserProfile>>('/users/me', { auth: true });
  return res?.data ?? null;
});

export async function fetchRecommended(limit = 6): Promise<Property[]> {
  const res = await serverFetch<ApiResponse<Property[]>>(
    `/properties/recommended?limit=${limit}`,
    { auth: true }
  );
  return res?.data ?? [];
}

export async function fetchProperties(
  filters: SearchFiltersState
): Promise<PaginatedResponse<Property>> {
  const qs = buildSearchQuery(filters);
  const res = await serverFetch<PaginatedResponse<Property>>(
    `/properties${qs ? `?${qs}` : ''}`,
    { auth: true }
  );
  return (
    res ?? {
      data: [],
      meta: { page: 1, limit: 12, total: 0, total_pages: 0 },
    }
  );
}

export async function fetchPropertyBySlugOrId(idOrSlug: string): Promise<Property | null> {
  const res = await serverFetch<ApiResponse<Property>>(
    `/properties/${encodeURIComponent(idOrSlug)}`,
    { auth: true }
  );
  return res?.data ?? null;
}

export async function fetchMyProperties(
  filters: SearchFiltersState = {}
): Promise<PaginatedResponse<Property>> {
  const qs = buildSearchQuery(filters);
  const res = await serverFetch<PaginatedResponse<Property>>(
    `/properties/mine${qs ? `?${qs}` : ''}`,
    { auth: true }
  );
  return (
    res ?? {
      data: [],
      meta: { page: 1, limit: 12, total: 0, total_pages: 0 },
    }
  );
}

export async function fetchOwnerAnalytics(): Promise<OwnerAnalytics | null> {
  const res = await serverFetch<ApiResponse<OwnerAnalytics>>('/properties/mine/analytics', {
    auth: true,
  });
  return res?.data ?? null;
}

export async function fetchMyInquiries(): Promise<MyInquiriesResponse> {
  const res = await serverFetch<ApiResponse<MyInquiriesResponse>>('/inquiries/mine', {
    auth: true,
  });
  return res?.data ?? { received: [], sent: [] };
}

export async function fetchChatRooms(): Promise<ChatRoomsListResponse> {
  const res = await serverFetch<ApiResponse<ChatRoomsListResponse>>('/chat/rooms', {
    auth: true,
  });
  return res?.data ?? { rooms: [], total_unread: 0 };
}

export async function fetchSavedSearches(): Promise<SavedSearch[]> {
  const res = await serverFetch<ApiResponse<SavedSearch[]>>('/saved-searches', { auth: true });
  return res?.data ?? [];
}

export async function fetchNotifications(): Promise<NotificationsResponse> {
  const res = await serverFetch<ApiResponse<NotificationsResponse>>('/notifications', {
    auth: true,
  });
  return res?.data ?? { items: [], unread_count: 0 };
}

export async function fetchAdminOverview(): Promise<AdminOverview | null> {
  const res = await serverFetch<ApiResponse<AdminOverview>>('/admin/overview', { auth: true });
  return res?.data ?? null;
}

export async function fetchFavorites(
  filters: SearchFiltersState = {}
): Promise<PaginatedResponse<Property>> {
  const qs = buildSearchQuery(filters);
  const res = await serverFetch<PaginatedResponse<Property>>(
    `/favorites${qs ? `?${qs}` : ''}`,
    { auth: true }
  );
  return (
    res ?? {
      data: [],
      meta: { page: 1, limit: 12, total: 0, total_pages: 0 },
    }
  );
}

export async function fetchExchangeRates(): Promise<ExchangeRates> {
  const res = await serverFetch<ApiResponse<ExchangeRates>>('/reference/exchange-rates');
  return res?.data ?? DEFAULT_EXCHANGE_RATES;
}

export async function fetchAgents(): Promise<import('./types').AgentSummary[]> {
  const res = await serverFetch<ApiResponse<import('./types').AgentSummary[]>>('/agents');
  return res?.data ?? [];
}

export async function fetchAgentProfile(
  id: string
): Promise<import('./types').AgentProfileResponse | null> {
  const res = await serverFetch<ApiResponse<import('./types').AgentProfileResponse>>(
    `/agents/${encodeURIComponent(id)}`
  );
  return res?.data ?? null;
}

export async function fetchMarketStats(
  idOrSlug: string
): Promise<import('./types').MarketStatsResponse | null> {
  const res = await serverFetch<ApiResponse<import('./types').MarketStatsResponse>>(
    `/properties/${encodeURIComponent(idOrSlug)}/market-stats`
  );
  return res?.data ?? null;
}

export async function fetchBankRates(): Promise<import('./types').BankInterestRate[]> {
  const res = await serverFetch<ApiResponse<import('./types').BankInterestRate[]>>(
    '/reference/bank-rates'
  );
  return res?.data ?? [];
}

export async function fetchTransitStations(): Promise<import('./types').TransitStation[]> {
  const res = await serverFetch<ApiResponse<import('./types').TransitStation[]>>(
    '/reference/transit-stations'
  );
  return res?.data ?? [];
}

export async function fetchPriceHistory(
  idOrSlug: string
): Promise<import('./types').PriceHistoryPoint[]> {
  const res = await serverFetch<ApiResponse<import('./types').PriceHistoryPoint[]>>(
    `/properties/${encodeURIComponent(idOrSlug)}/price-history`
  );
  return res?.data ?? [];
}

export async function fetchSimilarProperties(
  idOrSlug: string,
  limit = 4
): Promise<Property[]> {
  const res = await serverFetch<ApiResponse<Property[]>>(
    `/properties/${encodeURIComponent(idOrSlug)}/similar?limit=${limit}`,
    { auth: true }
  );
  return res?.data ?? [];
}

export async function fetchAgentReviews(
  id: string
): Promise<import('./types').AgentReviewsResponse | null> {
  const res = await serverFetch<ApiResponse<import('./types').AgentReviewsResponse>>(
    `/agents/${encodeURIComponent(id)}/reviews`,
    { auth: true }
  );
  return res?.data ?? null;
}

export async function fetchCrmLeads(): Promise<import('./types').AgentLead[]> {
  const res = await serverFetch<ApiResponse<import('./types').AgentLead[]>>('/crm/leads', {
    auth: true,
  });
  return res?.data ?? [];
}

export async function fetchCrmCalendar(): Promise<import('./types').CalendarEventItem[]> {
  const res = await serverFetch<ApiResponse<import('./types').CalendarEventItem[]>>(
    '/crm/calendar',
    { auth: true }
  );
  return res?.data ?? [];
}

export async function fetchAgency(): Promise<import('./types').Agency | null> {
  const res = await serverFetch<ApiResponse<import('./types').Agency | null>>('/agency', { auth: true });
  return res?.data ?? null;
}

export async function fetchAgencyInvitations(): Promise<import('./types').AgencyInvitation[]> {
  const res = await serverFetch<ApiResponse<import('./types').AgencyInvitation[]>>('/agency/invitations', { auth: true });
  return res?.data ?? [];
}

export async function fetchTeamLeads(): Promise<import('./types').TeamLead[]> {
  const res = await serverFetch<ApiResponse<import('./types').TeamLead[]>>('/agency/leads', { auth: true });
  return res?.data ?? [];
}

export async function fetchMyRoleApplication(): Promise<import('./types').RoleApplication | null> {
  const res = await serverFetch<ApiResponse<import('./types').RoleApplication | null>>('/role-applications/mine', { auth: true });
  return res?.data ?? null;
}

/** null when the hotel is not answering. */
export async function fetchHotelInfo(): Promise<HotelInfo | null> {
  const res = await serverFetch<ApiResponse<HotelInfo>>('/hotels');
  return res?.data ?? null;
}

/** null when the hotel is not answering. */
export async function fetchHotelOffers(stay: Stay): Promise<HotelOffer[] | null> {
  const qs = new URLSearchParams({
    check_in: stay.checkIn,
    check_out: stay.checkOut,
    guests: String(stay.adults + stay.children),
  });
  const res = await serverFetch<ApiResponse<HotelOffer[]>>(`/hotels/search?${qs}`);
  if (!res) return null;
  // The search counts guests together, while each room also has its own limit for adults
  return res.data.filter((o) => o.room_type.max_adults >= stay.adults);
}

export async function fetchHotelBookings(): Promise<HotelBooking[]> {
  const res = await serverFetch<ApiResponse<HotelBooking[]>>('/hotel-bookings', { auth: true });
  return res?.data ?? [];
}

export async function fetchHotelBooking(id: string): Promise<HotelBooking | null> {
  const res = await serverFetch<ApiResponse<HotelBooking>>(`/hotel-bookings/${encodeURIComponent(id)}`, {
    auth: true,
  });
  return res?.data ?? null;
}

export async function fetchRentals(): Promise<RentalList> {
  const res = await serverFetch<ApiResponse<RentalList>>('/rentals', { auth: true });
  return res?.data ?? { items: [], this_month: { billed: 0, received: 0, late: 0 } };
}

export async function fetchRental(id: string): Promise<RentalDetail | null> {
  const res = await serverFetch<ApiResponse<RentalDetail>>(`/rentals/${encodeURIComponent(id)}`, { auth: true });
  return res?.data ?? null;
}

export async function fetchRentalBill(id: string): Promise<RentalBillDetail | null> {
  const res = await serverFetch<ApiResponse<RentalBillDetail>>(`/rental-bills/${encodeURIComponent(id)}`, { auth: true });
  return res?.data ?? null;
}
