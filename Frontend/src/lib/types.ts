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

export type UserRole = 'user' | 'agent' | 'agency_owner' | 'moderator' | 'admin';

export type ReviewStatus = 'pending' | 'approved' | 'rejected';

export interface UserProfile {
  id: string;
  email: string;
  display_name: string;
  photo_url: string | null;
  phone: string | null;
  gender: 1 | 2 | 3 | null;
  birthday: string | null;
  role: UserRole;
  email_verified_at?: string | null;
  bio?: string | null;
  agency_name?: string | null;
  license_no?: string | null;
  is_verified_agent?: boolean;
  response_rate?: number;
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
  is_featured?: boolean;
  featured_until?: string | null;
  virtual_tour_url?: string | null;
  video_tour_url?: string | null;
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
  share_count?: number;
  review_status?: ReviewStatus;
  review_note?: string | null;
  /** Since when the owner is asked whether it is still available. With status 4, no answer came in time. */
  asked_at?: string | null;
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
  share_count?: number;
  favorite_count: number;
  inquiry_count: number;
  pending_appointments: number;
}

export interface OwnerAnalytics {
  total_listings: number;
  verified_listings: number;
  total_views: number;
  total_shares?: number;
  total_favorites: number;
  total_inquiries: number;
  pending_appointments: number;
  properties: PropertyAnalyticsItem[];
}

export type SocialShareChannel =
  | 'facebook'
  | 'line'
  | 'x'
  | 'whatsapp'
  | 'telegram'
  | 'copy_link'
  | 'copy_caption'
  | 'download_card'
  | 'native';

export interface BankInterestRate {
  id: string;
  code: string;
  name_th: string;
  name_en: string;
  brand_color: string;
  mrr_rate: number;
  promo_rate_3y: number;
  effective_rate: number;
  max_ltv_percent: number;
  max_term_years: number;
  note_th: string;
  note_en: string;
  is_active: boolean;
  sort_order: number;
  created_at?: string;
  updated_at?: string;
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
  pending_reviews: number;
  pending_applications: number;
  pending_boosts: number;
}

export interface AdminUserItem {
  id: string;
  email: string;
  display_name: string;
  phone: string | null;
  role: UserRole;
  email_verified_at: string | null;
  suspended_until: string | null;
  suspension_reason: string | null;
  license_no: string | null;
  is_verified_agent?: boolean;
  agency_name?: string | null;
  last_sign_in_at: string | null;
  created_at: string;
  listing_count: number;
  /** Signs in with BF-HRM, which also decides the role */
  is_hrm?: boolean;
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
  is_featured?: boolean;
  featured_until?: string | null;
  view_count: number;
  owner_name: string;
  owner_email: string;
  owner_role: UserRole;
  owner_email_verified: boolean;
  owner_suspended: boolean;
  review_status: ReviewStatus;
  review_note: string | null;
  submitted_at: string;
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

export interface ChatReportItem {
  id: string;
  room_id: string;
  reporter_id: string;
  reporter_name: string;
  reported_user_id: string;
  reported_user_name: string;
  message_id: string | null;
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
  /** Rooms at BFhotel can be searched and booked. Older API versions leave it out. */
  hotels_enabled?: boolean;
  /** Baht for 7 days at the top. Absent while boosts are free for agents. */
  boost_price?: number;
}

export interface BoostOrder {
  id: string;
  property_id: string | null;
  listing_name: string;
  amount: number;
  days: number;
  status: 'waiting' | 'checking' | 'rejected' | 'paid' | 'cancelled';
  note: string | null;
  slip_at: string | null;
  created_at: string;
}

export interface BoostPayment {
  order: BoostOrder;
  promptpay_id: string;
  qr_payload: string;
}

export interface AdminBoostOrder extends Omit<BoostOrder, 'property_id'> {
  listing_slug: string | null;
  owner_name: string | null;
  owner_email: string | null;
  slip: string | null;
  decided_at: string | null;
}

export interface HotelRoomType {
  id: number;
  name: string;
  name_en: string | null;
  description: string | null;
  base_price: number;
  max_adults: number;
  max_children: number;
  size_sqm: number;
  bed_type: string | null;
  photo_url: string | null;
  amenities: string[];
}

export interface HotelInfo {
  hotel: {
    name: string;
    address: string;
    province: string;
    phone: string;
    latitude: number;
    longitude: number;
    check_in_time: string;
    check_out_time: string;
  };
  terms: {
    deposit_percent: number;
    hold_hours: number;
    free_cancel_days: number;
    late_cancel_fee_percent: number;
    no_show_fee_percent: number;
  };
  room_types: HotelRoomType[];
}

export interface HotelOffer {
  room_type: HotelRoomType;
  nights: number;
  available_rooms: number;
  average_nightly_rate: number;
  tax_amount: number;
  total_amount: number;
  deposit_amount: number;
}

export interface HotelReservation {
  confirmation_code: string;
  status: string;
  room_type_id: number;
  room_type_name: string;
  room_type_name_en: string | null;
  check_in_date: string;
  check_out_date: string;
  nights: number;
  adults: number;
  children: number;
  total_amount: number;
  paid_amount: number;
  refunded_amount: number;
  balance_due: number;
  deposit_due: number;
  deposit_due_at: string | null;
  free_cancel_until: string | null;
  late_cancel_fee_percent: number;
  no_show_fee_percent: number;
  cancellable: boolean;
  close_reason: string | null;
  payments: { amount: number; status: 'PENDING' | 'COMPLETED' | 'FAILED' | 'REFUNDED'; sent_at: string | null }[];
  refunds: { amount: number; status: 'PENDING' | 'COMPLETED' | 'REJECTED' }[];
  updated_at: string;
}

export interface HotelBooking {
  id: string;
  /** SENDING until the hotel answers, FAILED when it never received the booking, then the hotel's own status. */
  status: string;
  check_in_date: string;
  check_out_date: string;
  reservation: HotelReservation | null;
  created_at: string;
}

export interface HotelPromptPayQr {
  prompt_pay_id: string;
  merchant_name: string;
  amount: number;
  payload: string;
}

export interface HotelCancellationQuote {
  cancellable: boolean;
  paid: number;
  fee: number;
  refund: number;
  pending_slips: number;
}

export interface SearchFiltersState {
  q?: string;
  property_type?: string;
  listing_intent?: string;
  verified_only?: string;
  featured_only?: string;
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
  transit_station?: string;
  center_lat?: string;
  center_lng?: string;
  radius_km?: string;
  view?: string;
  sort?: string;
  page?: string;
  limit?: string;
}

export type ChatMessageType = 'text' | 'image' | 'location' | 'viewing_card';

export interface ChatMessageMetadata {
  image_url?: string;
  thumbnail_url?: string;
  latitude?: number;
  longitude?: number;
  label?: string;
  viewing_date?: string;
  viewing_time?: string;
  status?: 'pending' | 'confirmed' | 'declined' | 'completed';
  note?: string;
  [key: string]: unknown;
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
  is_blocked_by_me?: boolean;
  is_blocked_by_counterpart?: boolean;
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
  message_type?: ChatMessageType;
  metadata?: ChatMessageMetadata;
  read_at: string | null;
  created_at: string;
}

export interface ChatRoomsListResponse {
  rooms: ChatRoomSummary[];
  total_unread: number;
}

export interface PushSubscriptionItem {
  id: string;
  user_id: string;
  platform: string;
  endpoint_or_token: string;
  enabled: boolean;
  created_at: string;
  updated_at: string;
}

export interface AgentSummary {
  id: string;
  display_name: string;
  photo_url: string | null;
  bio: string;
  agency_name: string | null;
  license_no: string | null;
  is_verified_agent: boolean;
  response_rate: number;
  listing_count: number;
  verified_listings: number;
  total_views: number;
  avg_rating?: number;
  review_count?: number;
  member_since: string;
}

export interface AgentProfileStats {
  total_listings: number;
  verified_listings: number;
  featured_listings: number;
  total_views: number;
  avg_price: number;
}

export interface AgentProfileResponse {
  agent: AgentSummary;
  stats: AgentProfileStats;
  properties: Property[];
}

export interface MarketStatsResponse {
  property_id: string;
  listing_intent: string;
  property_type: number;
  province: string;
  district: string;
  property_price_per_unit: number;
  district_avg_per_unit: number;
  province_avg_per_unit: number;
  area_avg_per_unit: number;
  comparable_count: number;
  diff_percent_vs_area: number;
  price_position: 'below_market' | 'fair_market' | 'above_market' | string;
  estimated_min_price: number;
  estimated_mid_price: number;
  estimated_max_price: number;
  used_fallback: boolean;
}

export interface PriceEstimateResponse {
  province: string;
  district: string;
  property_type: number;
  listing_intent: string;
  property_size: number;
  avg_price_per_unit: number;
  comparable_count: number;
  estimated_min_price: number;
  estimated_mid_price: number;
  estimated_max_price: number;
  used_fallback: boolean;
}

export interface TransitStation {
  code: string;
  line: string;
  line_name: string;
  line_color: string;
  name_th: string;
  name_en: string;
  latitude: number;
  longitude: number;
}

export interface AgentReview {
  id: string;
  agent_id: string;
  reviewer_id: string;
  reviewer_name: string;
  reviewer_photo_url: string | null;
  property_id: string | null;
  property_name: string | null;
  rating: number;
  comment: string;
  is_verified_interaction: boolean;
  created_at: string;
  updated_at: string;
}

export interface AgentReviewsResponse {
  agent_id: string;
  avg_rating: number;
  review_count: number;
  can_review: boolean;
  items: AgentReview[];
}

export interface PriceHistoryPoint {
  id: string;
  property_id: string;
  price: number;
  note: string;
  recorded_at: string;
}

export type LeadStage = 'new' | 'contacted' | 'viewing' | 'negotiating' | 'closed' | 'lost';

export interface AgentLead {
  id: string;
  owner_id: string;
  property_id: string | null;
  property_name: string | null;
  property_slug: string | null;
  contact_user_id: string | null;
  chat_room_id: string | null;
  contact_name: string;
  contact_phone: string;
  contact_email: string;
  stage: LeadStage;
  budget: number | null;
  notes: string;
  next_follow_up: string | null;
  created_at: string;
  updated_at: string;
}

export interface RoleApplication {
  id: string;
  user_id: string;
  requested_role: 'agent' | 'agency_owner';
  license_no: string;
  agency_name: string;
  note: string;
  status: ReviewStatus;
  admin_note: string | null;
  decided_at: string | null;
  created_at: string;
}

export interface AdminRoleApplication extends RoleApplication {
  display_name: string;
  email: string;
  phone: string | null;
  current_role: UserRole;
}

export interface AgencyMember {
  user_id: string;
  display_name: string;
  email: string;
  photo_url: string | null;
  is_owner: boolean;
  status: 'invited' | 'active';
  live_listings: number;
  total_views: number;
  inquiries: number;
  open_leads: number;
  closed_leads: number;
}

export interface Agency {
  id: string;
  name: string;
  owner_name: string;
  is_owner: boolean;
  members: AgencyMember[];
}

export interface AgencyInvitation {
  agency_id: string;
  agency_name: string;
  owner_name: string;
  created_at: string;
}

export interface TeamLead {
  owner_name: string;
  lead: AgentLead;
}

export interface CalendarEventItem {
  id: string;
  source: 'inquiry' | 'chat_viewing_card' | 'lead_follow_up' | string;
  title: string;
  date: string;
  time_label: string;
  status: string;
  property_id: string | null;
  property_name: string | null;
  counterparty_name: string;
  note: string;
}

/** One contract, as the owner or the tenant sees it. Money is in whole baht. */
export interface Rental {
  id: string;
  is_owner: boolean;
  tenant_joined: boolean;
  invite_until: string | null;
  property_id: string | null;
  property_slug: string | null;
  room: string;
  owner_name: string;
  tenant_name: string;
  tenant_phone: string;
  rent: number;
  deposit: number;
  /** Satang for one unit, or null when there is no meter to read */
  water_rate: number | null;
  power_rate: number | null;
  water_start: number;
  power_start: number;
  bill_day: number;
  days_to_pay: number;
  promptpay_id: string;
  starts_on: string;
  ends_on: string | null;
  next_bill_on: string;
  ended_on: string | null;
  deposit_returned: number | null;
  end_note: string | null;
}

export interface RentalBill {
  id: string;
  rental_id: string;
  month: string;
  rent: number;
  water_from: number | null;
  water_to: number | null;
  water_rate: number | null;
  water_amount: number;
  power_from: number | null;
  power_to: number | null;
  power_rate: number | null;
  power_amount: number;
  extras: { label: string; amount: number }[];
  total: number;
  status: 'draft' | 'waiting' | 'checking' | 'rejected' | 'paid' | 'cancelled';
  due_on: string;
  issued_at: string | null;
  has_slip: boolean;
  slip_at: string | null;
  note: string | null;
  paid_at: string | null;
  paid_how: 'slip' | 'cash' | 'transfer' | null;
}

export interface RentalItem extends Rental {
  open_bill: RentalBill | null;
  open_repairs: number;
}

export interface RentalList {
  items: RentalItem[];
  this_month: { billed: number; received: number; late: number };
}

export interface RentalRepair {
  id: string;
  by_owner: boolean;
  title: string;
  detail: string;
  status: 'new' | 'planned' | 'done' | 'cancelled';
  visit_on: string | null;
  answer: string;
  photos: string[];
  created_at: string;
}

export interface RentalFile {
  id: string;
  name: string;
  mime: string;
  size: number;
}

export interface RentalDetail {
  rental: Rental;
  bills: RentalBill[];
  repairs: RentalRepair[];
  files: RentalFile[];
}

export interface RentalBillDetail {
  bill: RentalBill;
  rental: Rental;
  /** The text of the PromptPay QR code, while the bill can be paid */
  qr_payload: string | null;
}
