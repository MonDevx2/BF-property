# เอกสารทางเทคนิค BF-property v2 (Web, Rust API & PostgreSQL)

เอกสารฉบับนี้จัดทำขึ้นสำหรับ **นักพัฒนา (Developers) และผู้ดูแลระบบ (DevOps / Maintainers)** เพื่ออ้างอิงสถาปัตยกรรม โครงสร้างโค้ด ฐานข้อมูล PostgreSQL ความปลอดภัย REST API และการทดสอบระบบ **BF-property v2**

- **ดาวน์โหลดเอกสารทางเทคนิคฉบับ PDF (ภาษาไทย)**: [BF-property-Web-API-Technical-Docs-TH.pdf](BF-property-Web-API-Technical-Docs-TH.pdf)
- **คู่มือการใช้งานสำหรับผู้ใช้ทั่วไป**: [USER_MANUAL.md](USER_MANUAL.md) · [BF-property-Web-User-Manual-TH.pdf](BF-property-Web-User-Manual-TH.pdf)

---

## 1. สถาปัตยกรรมระบบ (System Architecture)

```mermaid
flowchart LR
  Browser["Web Browser"] --> Next["Next.js 16.5.3 SSR + BFF\n(Port 3000 · HttpOnly Cookies)"]
  Mobile["Flutter 3.50 Mobile\n(BF-property-Mobile)"] --> Api["Rust API · Axum 0.8 + SQLx 0.8\n(Port 8080 · /api/v1 · /docs)"]
  Next -->|"/api/proxy/* & SSR fetch"| Api
  Next -->|"/uploads/* rewrite"| Api
  Api --> Pg[("PostgreSQL 17\n(Port 5432)")]
  Api --> Uploads[("Local Storage\n./uploads")]
  Api --> Mail["SMTP / Mailpit\n(Port 1025 / 8025)"]
  Api --> Fx1["open.er-api.com\n(Primary FX)"]
  Api --> Fx2["frankfurter.dev\n(Secondary FX)"]
```

| ชั้นระบบ | เทคโนโลยีหลัก | หมายเหตุ |
| :--- | :--- | :--- |
| **Backend API** | Rust (`edition = 2021`), `axum 0.8`, `sqlx 0.8`, `tokio 1`, `reqwest 0.12` (`rustls-tls`), `utoipa 5` / `utoipa-swagger-ui 9` | REST API มาตรฐาน JSON + OpenAPI 3.1 (`/docs`) + static files (`/uploads`) |
| **Database** | PostgreSQL 17 (`postgres:17-alpine`) | Auto-run SQLx migrations และ seed ข้อมูล/ภาพตัวอย่างตอนเริ่มระบบ |
| **Auth & Security** | `argon2 0.5` (Argon2id), `jsonwebtoken 9`, `sha2`, `tower-http 0.6` | Native PostgreSQL Auth 100% — ไม่มี Firebase/Facebook/Google OAuth |
| **Frontend Web** | Next.js `16.5.3` (App Router SSR), React `19.3.1`, TypeScript `5.8`, Vanilla CSS, **LINE Seed Sans TH** (`WOFF2`, SIL OFL 1.1), `leaflet 1.9`, `zod 3.25`, `vitest 3.2` | BFF proxy สำหรับ HttpOnly cookies, 21 dynamic SSR routes |

---

## 2. โครงสร้างโปรเจกต์

```text
BF-property/
├── Backend/
│   ├── Cargo.toml
│   ├── Dockerfile
│   ├── migrations/
│   │   └── 20260101000001_initial_schema.sql
│   ├── seed_assets/                    # ภาพประกอบเวกเตอร์ไร้ลิขสิทธิ์ 9 ไฟล์ (.jpg)
│   └── src/
│       ├── main.rs / lib.rs / config.rs / db.rs / error.rs / openapi.rs
│       ├── dto/                        # Request/Response schemas + validator
│       ├── handlers/                   # auth, users, properties, uploads, favorites, inquiries, subscriptions, reference, health
│       ├── middleware/                 # auth (JWT extractor), rate_limit
│       ├── models/                     # SQLx/Serde entities
│       ├── services/                   # auth, user, property, favorite, inquiry, exchange_rate_service
│       └── utils/                      # jwt, password, slug, upload (magic bytes), mailer
├── Frontend/
│   ├── next.config.ts                  # /uploads/:path* rewrite proxy → API
│   ├── package.json / tsconfig.json / vitest.config.ts
│   ├── public/
│   │   ├── fonts/line-seed/            # LINE Seed Sans TH WOFF2 (5 weights) + LICENSE.txt (SIL OFL 1.1)
│   │   └── images/                     # hero/, types/, provinces/ (เวกเตอร์ไร้ลิขสิทธิ์ 10 ไฟล์)
│   └── src/
│       ├── app/                        # 21 SSR pages + /api/{auth,preferences,proxy} BFF routes
│       ├── components/                 # AppShell, HeroSearch, SearchFilters, ListingWizard, LoanCalculator, LeafletMap ฯลฯ
│       └── lib/                        # api-server, api-client, bff-helpers, currency, loan, provinces, i18n/{th,en,zh}
├── docs/                               # USER_MANUAL.md, TECHNICAL_DOCS.md, PDFs, screenshots/
├── docker-compose.yml                  # postgres, mailpit, api, web
├── Makefile                            # db, api, web, test, up, down
└── .env.example
```

---

## 3. การติดตั้งและรันบนเครื่อง Local

### ข้อกำหนดเบื้องต้น
- Docker & Docker Compose v2
- Rust toolchain (stable) & Cargo (กรณีรัน Backend นอก Docker)
- Node.js 22+ & npm (กรณีรัน Frontend นอก Docker)

### วิธี A: Docker สำหรับ PostgreSQL + รัน API & Web บนเครื่อง
```bash
cp .env.example .env
docker compose up -d postgres          # หรือ make db

# Terminal 1: Rust API (พอร์ต 8080, auto-migrate + seed)
cd Backend && cargo run                # หรือ make api

# Terminal 2: Next.js 16 SSR (พอร์ต 3000)
cd Frontend && npm install && npm run dev   # หรือ make web
```

### วิธี B: Full Stack ผ่าน Docker Compose
```bash
docker compose up --build -d           # เปิด postgres, mailpit, api, web
docker compose down                    # หยุดระบบ
```

- **Web App**: `http://localhost:3000`
- **REST API**: `http://localhost:8080/api/v1`
- **Swagger UI / OpenAPI JSON**: `http://localhost:8080/docs` · `http://localhost:8080/api/v1/openapi.json`
- **Mailpit UI**: `http://localhost:8025`
- **Seed Demo User**: `demo@bf-property.com` / `Password123!` (เมื่อ `SEED_DEMO_DATA=true`)

---

## 4. Environment Variables (`.env.example` / `config.rs`)

| ตัวแปร | ค่าเริ่มต้น | คำอธิบาย |
| :--- | :--- | :--- |
| `DATABASE_URL` | `postgres://bfproperty:bfproperty@localhost:5432/bfproperty` | Connection string ของ PostgreSQL 17 |
| `APP_ENV` | `development` | โหมดระบบ (`development` / `production` / `test`) |
| `API_HOST` / `API_PORT` | `0.0.0.0` / `8080` | ที่อยู่ bind ของ Rust API |
| `RUST_LOG` | `info,bf_property_api=debug` | ระดับ log ของ `tracing-subscriber` |
| `JWT_SECRET` | *(ต้องเปลี่ยนใน production)* | คีย์เซ็น JWT Access Token (แนะนำ ≥ 32 ตัวอักษร) |
| `JWT_ACCESS_EXPIRES_SECS` | `3600` | อายุ Access Token (วินาที) |
| `JWT_REFRESH_EXPIRES_DAYS` | `30` | อายุ Refresh Token (วัน) |
| `CORS_ORIGINS` | `http://localhost:3000,http://127.0.0.1:3000,http://localhost:8080` | รายการ origin ที่อนุญาต (คั่นด้วย `,`) |
| `UPLOAD_DIR` | `./uploads` | โฟลเดอร์เก็บไฟล์อัปโหลดและ `seed/` |
| `SEED_ASSETS_DIR` | `./seed_assets` | ต้นฉบับภาพตัวอย่าง (`copy_seed_assets` sync ทุกครั้งที่เปิด API) |
| `PUBLIC_BASE_URL` | `http://localhost:8080` | Base URL สาธารณะ |
| `SEED_DEMO_DATA` | `true` (ใน dev) | สร้างบัญชีเดโมและประกาศตัวอย่าง 8 รายการ |
| `RATE_LIMIT_PER_MINUTE` | `120` | จำกัดจำนวน request ต่อนาทีสำหรับ `/api/v1/auth/*` |
| `SMTP_HOST` / `SMTP_PORT` | *(ว่าง)* / `1025` | SMTP server (เช่น `mailpit`) |
| `SMTP_USER` / `SMTP_PASS` / `SMTP_FROM` | *(ว่าง)* / *(ว่าง)* / `noreply@bf-property.local` | ค่าส่งอีเมลรีเซ็ตรหัสผ่าน |
| `NEXT_PUBLIC_API_URL` | `http://localhost:8080` | API origin ฝั่ง client ของ Next.js |
| `API_INTERNAL_URL` | `http://localhost:8080/api/v1` | API URL ภายในสำหรับ SSR / BFF (`http://api:8080/api/v1` ใน Docker) |

---

## 5. ฐานข้อมูล PostgreSQL 17 Schema

Migration: `Backend/migrations/20260101000001_initial_schema.sql` (ใช้ `pgcrypto` + trigger `set_updated_at()`)

| ตาราง | Primary Key / Relations | คอลัมน์สำคัญ & Constraints |
| :--- | :--- | :--- |
| **`users`** | `id UUID` | `email UNIQUE`, `password_hash` (Argon2id), `display_name`, `photo_url`, `phone`, `gender CHECK (1..3)`, `birthday`, `role CHECK ('user','admin')`, `last_sign_in_at`, timestamps |
| **`refresh_tokens`** | `id UUID` → `users(id) CASCADE` | `token_hash UNIQUE` (SHA-256), `expires_at`, `revoked_at`; index `user_id` |
| **`password_reset_tokens`** | `id UUID` → `users(id) CASCADE` | `token_hash UNIQUE`, `expires_at`, `used_at`; index `user_id` |
| **`properties`** | `id UUID` → `users(id) CASCADE` | `slug UNIQUE`, `name`, `project_name`, `building`, `property_type (1..3)`, `status (1..4)`, `price BIGINT >= 0`, `property_size > 0`, `family_size (1..3)`, `bedrooms/bathrooms/floors/parking_spaces`, `year_built (1900..2100)`, `detail`, `latitude/longitude`, `address/landmark/sub_district/district/province/zip_code`, `furniture/central_services/nearby_places/outside_images/inside_images JSONB`, `first_image`, `contact_email`, `view_count` |
| **`favorites`** | `(user_id, property_id)` CASCADE | เชื่อมผู้ใช้กับประกาศที่บันทึกโปรด |
| **`subscriptions`** | `id UUID` | `email UNIQUE`, `subscribed_at` |
| **`contact_inquiries`** | `id UUID` → `properties(id) CASCADE` | `name`, `email`, `phone`, `message`, `created_at`; index `(property_id, created_at DESC)` |
| **`system_settings`** | `key TEXT` | `value JSONB` (ค่าเริ่มต้น `maintenance: false`, `announcement: {active: false}`) |

**Indexes สำคัญ**: `idx_properties_province`, `idx_properties_type_status`, `idx_properties_price`, `idx_properties_owner_id`, `idx_properties_created_at DESC`.

---

## 6. ความปลอดภัยและการจัดการไฟล์อัปโหลด

- **Password Hashing**: `Argon2id` พร้อม random salt ต่อผู้ใช้
- **Token Rotation**: JWT Access Token (อายุสั้น) + Opaque Refresh Token เก็บเฉพาะ SHA-256 hash ใน PostgreSQL และ revoke ตัวเก่าทุกครั้งที่ refresh
- **Next.js BFF Cookies**: `/api/auth/*` และ `/api/proxy/[...path]` เก็บ tokens ใน `HttpOnly` cookie ไม่เปิดเผยให้ JavaScript ฝั่ง browser
- **Rate Limiting**: Middleware เฉพาะกลุ่ม `/api/v1/auth/*` (`RATE_LIMIT_PER_MINUTE`, default 120 req/min)
- **HTTP Headers & Limits**: `DefaultBodyLimit` 30 MB, `X-Content-Type-Options: nosniff`, `X-Frame-Options: DENY`, CORS allowlist + credentials
- **Upload Magic-byte Validation (`Backend/src/utils/upload.rs`)**:
  - ตรวจ byte signature จริง (ไม่เชื่อแค่นามสกุลหรือ Content-Type): JPEG (`FF D8 FF`), PNG (`89 50 4E 47 0D 0A 1A 0A`), WebP (`RIFF....WEBP`)
  - จำกัดขนาด **`5 MB` (`5 * 1024 * 1024` bytes)** ต่อไฟล์
  - `sanitize_category()` อนุญาตเฉพาะ `outside`, `inside`, `avatars` (ป้องกัน path traversal)
  - `remove_local_upload_if_owned()` ป้องกันการลบไฟล์ใน `uploads/seed/` หรือ `..`

---

## 7. ระบบอัตราแลกเปลี่ยนเรียลไทม์ (`ExchangeRateService`)

ไฟล์: `Backend/src/services/exchange_rate_service.rs`
- **Primary Source**: `https://open.er-api.com/v6/latest/THB`
- **Secondary Source**: `https://api.frankfurter.dev/v1/latest?base=THB&symbols=USD,CNY`
- **Cache & TTL**: เก็บใน `Arc<RwLock<Option<CachedRates>>>` — live cache **600 วินาที (10 นาที)**, fallback cache **60 วินาที**, HTTP timeout **6 วินาที**
- **Validation & Fallback**: ตรวจ `is_finite() && > 0 && < 10_000`; หาก API ต้นทางขัดข้องจะคืน stale cache (`is_live: false`) หรือค่าเริ่มต้น (`USD: 0.0294`, `CNY: 0.206`, `source: "fallback"`)
- **Frontend Integration**: SSR โหลดเรตตั้งแต่ request แรก, Header มีปุ่มรีเฟรช (`?refresh=true`), และคำนวณใหม่ทันทีเมื่อเปลี่ยนสกุลเงิน

---

## 8. REST API Reference (`/api/v1`) & Swagger UI

![Swagger UI แสดงกลุ่ม Reference และ exchange-rates](screenshots/api_swagger.png)

| กลุ่ม | Method & Endpoint | Auth | คำอธิบาย |
| :--- | :--- | :---: | :--- |
| **Health / System** | `GET /health`, `GET /health/ready`, `GET /api/v1/system/status` | Public | ตรวจ liveness, DB readiness, สถานะปิดปรับปรุงและประกาศ |
| **Auth** | `POST /auth/register`, `/login`, `/refresh`, `/logout`, `/forgot-password`, `/reset-password` | Public | สมัคร/เข้าสู่ระบบ/หมุนเวียนโทเคน/รีเซ็ตรหัสผ่าน (rate-limited) |
| **Auth** | `PUT /auth/change-password` | Bearer | เปลี่ยนรหัสผ่านของผู้ใช้ปัจจุบัน |
| **Users** | `GET /users/me`, `PUT /users/me`, `POST /users/me/avatar` | Bearer | อ่าน/แก้ไขโปรไฟล์ และอัปโหลดรูปโปรไฟล์ |
| **Properties** | `GET /properties`, `GET /properties/recommended`, `GET /properties/{id_or_slug}` | Public | ค้นหา กรอง 77 จังหวัด เรียงลำดับ ดูแนะนำ และรายละเอียด |
| **Properties** | `GET /properties/mine`, `POST /properties`, `PUT /properties/{id}`, `PATCH /properties/{id}/status`, `DELETE /properties/{id}` | Bearer | จัดการประกาศของเจ้าของ (owner check) |
| **Uploads** | `POST /uploads/images?category=outside\|inside\|avatars` | Bearer | อัปโหลดหลายภาพ (JPEG/PNG/WebP magic-byte, ≤ 5 MB/ไฟล์) |
| **Favorites** | `GET /favorites`, `POST /favorites/{property_id}`, `DELETE /favorites/{property_id}` | Bearer | จัดการรายการโปรด |
| **Inquiries** | `POST /properties/{id}/inquiries` (Public), `GET /properties/{id}/inquiries` (Bearer Owner) | Mixed | ส่งและอ่านข้อความติดต่อเจ้าของประกาศ |
| **Subscriptions** | `POST /subscriptions` | Public | สมัครรับจดหมายข่าว |
| **Reference** | `GET /reference/provinces`, `GET /reference/options`, `GET /reference/exchange-rates?refresh=true` | Public | 77 จังหวัด, ตัวเลือกตัวกรอง + เรตสด, อัตราแลกเปลี่ยน THB/USD/CNY |

### รูปแบบ Error Response มาตรฐาน (`Backend/src/error.rs`)
```json
{
  "error": {
    "code": "VALIDATION_ERROR",
    "message": "Validation failed",
    "details": { "field": ["error message"] }
  }
}
```
Codes: `BAD_REQUEST` (400), `UNAUTHORIZED` (401), `FORBIDDEN` (403), `NOT_FOUND` (404), `CONFLICT` (409), `VALIDATION_ERROR` (422), `RATE_LIMITED` (429), `INTERNAL_ERROR` (500).

---

## 9. การทดสอบ, Lint และ Production Build

```bash
# Rust API (unit + Postgres integration tests) และ Clippy strict check
cd Backend
cargo test
cargo clippy --all-targets -- -D warnings

# Next.js 16 SSR Web (typecheck, Vitest, production build)
cd Frontend
npm run typecheck
npm test
npm run build
```

ผลตรวจสอบล่าสุด:
- **Backend**: `cargo test` **21/21 passed** (19 unit + 2 Postgres integration), `clippy -D warnings` **0 errors / 0 warnings**
- **Frontend**: `tsc --noEmit` **0 errors**, Vitest **5/5 files (21/21 tests) passed**, SSR build **21 dynamic routes clean**

---

## 10. Git Branching & นโยบาย Asset

- **`master`**: Release หลักของ BF-property v2 (Merge จาก `feat/modernize-v2`)
- **`v1-legacy` (tag)**: Snapshot สำรองโค้ดเดิม React 17 + Firebase
- **Feature branches**: `feat/rust-postgres-api`, `feat/nextjs-ssr-web`, `feat/modernize-v2`
- **Asset Policy**: ภาพใน `Backend/seed_assets/` และ `Frontend/public/images/{hero,types,provinces}/` เป็นภาพประกอบเวกเตอร์ไร้ลิขสิทธิ์ 100% (`Backend/uploads/` ถูก gitignore และ sync อัตโนมัติจาก `seed_assets/` ตอน API เริ่มทำงาน)
