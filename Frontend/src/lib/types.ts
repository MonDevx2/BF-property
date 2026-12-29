export type Locale = 'th' | 'en' | 'zh';
export type CurrencyCode = 'THB' | 'USD' | 'CNY';
export type ThemeMode = 'light' | 'dark';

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
  status: 1 | 2 | 3 | 4;
  price: number;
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
  name: string;
  email: string;
  phone: string;
  message: string;
  created_at: string;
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
  sort?: string;
  page?: string;
  limit?: string;
}
