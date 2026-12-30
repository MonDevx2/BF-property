export type Locale = 'th' | 'en' | 'zh';
export type CurrencyCode = 'THB' | 'USD' | 'CNY';
export type ThemeMode = 'light' | 'dark';
export type ListingIntent = 'sale' | 'rent';

export interface ExchangeRates {
  base: string;
  rates: Record<CurrencyCode, number>;
  thb_per_unit: Record<CurrencyCode, number>;
  source: string;
  is_live: boolean;
  updated_at: string;
  ttl_seconds: number;
}

export interface PaginationMeta {
  page: number;
  limit: number;
  total: number;
  total_pages: number;
}

export interface ApiResponse<T> {
  data: T;
}

export interface PaginatedResponse<T> {
  data: T[];
  meta: PaginationMeta;
}

export interface ImageItem {
  original: string;
  thumbnail: string;
}

export interface NearbyPlace {
  name: string;
  distance_meters: number;
}

export interface UserProfile {
  id: string;
  email: string;
  display_name: string;
  photo_url: string | null;
  phone: string | null;
  gender: 1 | 2 | 3 | null;
  birthday: string | null;
  role: string;
  email_verified_at?: string | null;
  last_sign_in_at: string | null;
  created_at: string;
  favorite_ids: string[];
}

export interface Property {
  id: string;
  owner_id: string;
  slug: string;
  name: string;
  project_name: string | null;
  building: string | null;
  property_type: 1 | 2 | 3;
  listing_intent?: ListingIntent;
  status: 1 | 2 | 3 | 4;
  price: number;
  rent_deposit?: number | null;
  min_lease_months?: number | null;
  is_verified?: boolean;
  last_price?: number | null;
  property_size: number;
  price_per_unit: number;
  family_size: 1 | 2 | 3;
  bedrooms: number;
  bathrooms: number;
  floors: number;
  parking_spaces: number;
  year_built: number | null;
  detail: string;
  latitude: number;
  longitude: number;
  address: string;
  landmark: string;
  sub_district: string;
  district: string;
  province: string;
  zip_code: string;
  furniture: string[];
  central_services: string[];
  nearby_places: NearbyPlace[];
  first_image: string | null;
  outside_images: ImageItem[];
  inside_images: ImageItem[];
  contact_email: string;
  owner_name: string;
  view_count: number;
  is_favorite: boolean;
  created_at: string;
  updated_at: string;
}

export interface ContactInquiry {
  id: string;
  property_id: string;
  sender_user_id?: string | null;
  name: string;
  email: string;
  phone: string;
  message: string;
  preferred_date?: string | null;
  preferred_time?: string | null;
  appointment_status?: 'pending' | 'confirmed' | 'declined' | 'completed';
  created_at: string;
}

export interface InquiryThreadSummary extends ContactInquiry {
  property_name: string;
  property_slug: string;
  reply_count: number;
}

export interface InquiryReply {
  id: string;
  inquiry_id: string;
  sender_user_id: string | null;
  sender_name: string;
  sender_role: 'buyer' | 'owner' | 'admin';
  message: string;
  created_at: string;
}

export interface MyInquiriesResponse {
  received: InquiryThreadSummary[];
  sent: InquiryThreadSummary[];
}

export interface SavedSearch {
  id: string;
  user_id: string;
  name: string;
  filters: Record<string, string | number | boolean | undefined>;
  notify_email: boolean;
  created_at: string;
}

export interface AppNotification {
  id: string;
  user_id: string;
  kind: string;
  title: string;
  body: string;
  link: string | null;
  is_read: boolean;
  created_at: string;
}

export interface NotificationsResponse {
  items: AppNotification[];
  unread_count: number;
}

export interface PropertyAnalyticsItem {
  id: string;
  slug: string;
  name: string;
  listing_intent: string;
  status: number;
  is_verified: boolean;
  price: number;
  view_count: number;
  favorite_count: number;
  inquiry_count: number;
  pending_appointments: number;
}

export interface OwnerAnalytics {
  total_listings: number;
  verified_listings: number;
  total_views: number;
  total_favorites: number;
  total_inquiries: number;
  pending_appointments: number;
  properties: PropertyAnalyticsItem[];
}

export interface AdminOverview {
  total_users: number;
  verified_users: number;
  total_properties: number;
  sale_properties: number;
  rent_properties: number;
  verified_properties: number;
  open_reports: number;
  total_inquiries: number;
  pending_appointments: number;
}

export interface AdminUserItem {
  id: string;
  email: string;
  display_name: string;
  phone: string | null;
  role: string;
  email_verified_at: string | null;
  last_sign_in_at: string | null;
  created_at: string;
  listing_count: number;
}

export interface AdminPropertyItem {
  id: string;
  slug: string;
  name: string;
  property_type: number;
  listing_intent: string;
  status: number;
  price: number;
  province: string;
  is_verified: boolean;
  view_count: number;
  owner_name: string;
  owner_email: string;
  open_reports: number;
  created_at: string;
}

export interface AdminReportItem {
  id: string;
  property_id: string;
  property_name: string;
  property_slug: string;
  owner_email: string;
  reporter_user_id: string | null;
  reporter_email: string | null;
  reason: string;
  details: string;
  status: 'open' | 'reviewed' | 'resolved' | 'dismissed';
  admin_note: string | null;
  created_at: string;
  updated_at: string;
}

export interface SystemStatus {
  maintenance: boolean;
  announcement: {
    active: boolean;
    text: string | null;
  };
}

export interface SearchFiltersState {
  q?: string;
  property_type?: string;
  listing_intent?: string;
  verified_only?: string;
  province?: string;
  min_price?: string;
  max_price?: string;
  min_size?: string;
  max_size?: string;
  family_size?: string;
  bedrooms?: string;
  bathrooms?: string;
  parking_spaces?: string;
  has_furniture?: string;
  min_lat?: string;
  max_lat?: string;
  min_lng?: string;
  max_lng?: string;
  view?: string;
  sort?: string;
  page?: string;
  limit?: string;
}

export interface ChatRoomSummary {
  id: string;
  property_id: string;
  property_name: string;
  property_slug: string;
  property_image: string | null;
  property_price: number;
  listing_intent: string;
  buyer_id: string;
  seller_id: string;
  counterpart_id: string;
  counterpart_name: string;
  counterpart_avatar: string | null;
  counterpart_role: 'buyer' | 'seller';
  counterpart_online: boolean;
  last_message_preview: string;
  last_message_at: string;
  unread_count: number;
  created_at: string;
}

export interface ChatMessage {
  id: string;
  room_id: string;
  sender_id: string;
  sender_name: string;
  body: string;
  read_at: string | null;
  created_at: string;
}

export interface ChatRoomsListResponse {
  rooms: ChatRoomSummary[];
  total_unread: number;
}
