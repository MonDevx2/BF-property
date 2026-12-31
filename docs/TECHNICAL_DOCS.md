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
  Next -->|"/uploads/*"| Api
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
│   ├── next.config.ts                  # security headers, redirects ของลิงก์เก่า
│   ├── package.json / tsconfig.json / vitest.config.ts
│   ├── public/
│   │   ├── fonts/line-seed/            # LINE Seed Sans TH WOFF2 (5 weights) + LICENSE.txt (SIL OFL 1.1)
│   │   └── images/                     # hero/, types/, provinces/ (เวกเตอร์ไร้ลิขสิทธิ์ 10 ไฟล์)
│   └── src/
│       ├── app/                        # 21 SSR pages + /api/{auth,preferences,proxy} BFF routes + /uploads (รูปจาก API)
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
| `APP_ENV` | `production` (`.env.example` ตั้งเป็น `development`) | โหมดระบบ (`development` / `production` / `test`) |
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
| `TRUST_PROXY` | `false` | ใช้ที่อยู่ท้ายสุดใน `X-Forwarded-For` เมื่อ API อยู่หลัง reverse proxy โดยตรง |
| `WEB_PROXY_SECRET` | *(ว่าง)* | รหัสที่ BFF ใช้ยืนยันตัวกับ API เพื่อส่งที่อยู่ของผู้ใช้เว็บมานับโควตา (production ≥ 32 ตัวอักษร) |
| `SMTP_HOST` / `SMTP_PORT` | *(ว่าง)* / `1025` | SMTP server (เช่น `mailpit`) |
| `SMTP_USER` / `SMTP_PASS` / `SMTP_FROM` | *(ว่าง)* / *(ว่าง)* / `noreply@bf-property.local` | ค่าส่งอีเมลรีเซ็ตรหัสผ่าน |
| `NEXT_PUBLIC_API_URL` | `http://localhost:8080` | API origin ฝั่ง client ของ Next.js |
| `SITE_URL` | `http://localhost:3000` | ที่อยู่เว็บสาธารณะ ใช้ใน sitemap, robots, Open Graph และ QR โบรชัวร์ อ่านตอนรัน |
| `API_INTERNAL_URL` | `http://localhost:8080/api/v1` | API URL ภายในสำหรับ SSR / BFF (`http://api:8080/api/v1` ใน Docker) |

---

## 5. ฐานข้อมูล PostgreSQL 17 Schema

Migration: `Backend/migrations/20260101000001_initial_schema.sql` (ใช้ `pgcrypto` + trigger `set_updated_at()`)

| ตาราง | Primary Key / Relations | คอลัมน์สำคัญ & Constraints |
| :--- | :--- | :--- |
| **`users`** | `id UUID` | `email UNIQUE`, `password_hash` (Argon2id), `display_name`, `photo_url`, `phone`, `gender CHECK (1..3)`, `birthday`, `role CHECK ('user','agent','agency_owner','moderator','admin')`, `last_sign_in_at`, timestamps |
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


---

## 11. รายละเอียดทางเทคนิคเพิ่มเติมในเวอร์ชัน v2.1

### 11.1 Database Migration (`20260102000002_v2_1_features.sql`)
- ขยายตาราง `users`: เพิ่ม `email_verified_at TIMESTAMPTZ`
- ขยายตาราง `properties`: เพิ่ม `listing_intent` (`'sale' | 'rent'`), `rent_deposit`, `min_lease_months`, `is_verified`, `last_price` + index `idx_properties_listing_intent`, `idx_properties_lat_lng`, `idx_properties_verified`
- ขยายตาราง `contact_inquiries`: เพิ่ม `sender_user_id`, `preferred_date`, `preferred_time`, `appointment_status`
- เพิ่ม 5 ตารางใหม่: `email_verification_tokens`, `saved_searches`, `notifications`, `inquiry_replies`, `property_reports` (พร้อม trigger `trg_property_reports_updated_at`)

### 11.2 Rust Image Optimization Pipeline (`image 0.25`)
- ไฟล์ `Backend/src/utils/upload.rs` ใช้ pure-Rust `image = { version = "0.25", default-features = false, features = ["jpeg", "png", "webp"] }`
- ปรับขนาดภาพต้นฉบับอัตโนมัติไม่เกิน `1600px` (Lanczos3), แปลง JPEG/WebP เป็น JPEG quality 85 (คง PNG เมื่อต้นฉบับเป็น PNG) และสร้างภาพย่อจริง **`*_thumb.<ext>`** ขนาดไม่เกิน `480px` พร้อมลบทั้งไฟล์หลักและ thumbnail เมื่อลบประกาศ

### 11.3 RBAC, Alerts, SEO & Standalone Web Runner
- **Admin RBAC**: `AdminUser` extractor ใน `Backend/src/middleware/auth.rs` ตรวจ `role == "admin"` (คืน `403 FORBIDDEN` สำหรับผู้ใช้ทั่วไป) ส่วน `StaffUser` ยอมรับทั้ง `moderator` และ `admin` (ดูหัวข้อ v2.7)
- **Automated Alerts**: Price-drop detection (`PUT /properties/{id}`) และ Saved Search matching (`POST /properties`) สร้าง notification ใน DB และส่งอีเมลผ่าน `Mailer` (`lettre`)
- **SEO**: `Frontend/src/app/properties/[slug]/page.tsx` เพิ่ม dynamic `generateMetadata` (OpenGraph + Twitter Card `summary_large_image`) และ `schema.org` `RealEstateListing` JSON-LD พร้อม `sitemap.ts` และ `robots.ts`
- **Next.js Standalone Runner**: `Frontend/scripts/start-standalone.mjs` sync โฟลเดอร์ `public/` และ `.next/static/` เข้า `.next/standalone/` ก่อนรัน `node .next/standalone/server.js` เพื่อให้ `npm run start` ทำงานได้ไร้ warning กับ `output: 'standalone'`
- **CI Workflow**: `.github/workflows/ci.yml` รัน Postgres 17 service + `cargo clippy --all-targets -- -D warnings` + `cargo test` + `npm run typecheck` + `npm test` + `npm run build`
- **ผลทดสอบล่าสุด v2.1**: Backend `cargo test` **35/35 passed** (28 unit + 3 Postgres integration + 4 `security_pentest`), `clippy -D warnings` **0 warnings**; Frontend `npm audit` **0 vulnerabilities**, `npm test` **28/28 passed**, `npm run build` **29 routes clean**.

---

## 12. Security Hardening & Penetration Testing (OWASP Top 10 / API Top 10)

รายงานฉบับเต็ม: [`docs/SECURITY_PENTEST_REPORT.md`](SECURITY_PENTEST_REPORT.md) (**20/20 ช่องโหว่แก้ไขและตรวจสอบแล้ว — Critical 6, High 8, Medium 6**)

- **Migration (`20260103000003_security_hardening.sql`)**: เพิ่ม `users.token_version`, `failed_login_attempts`, `locked_until` และตาราง `security_audit_logs` พร้อม endpoint `GET /api/v1/admin/audit-logs`
- **Auth & Session Security**: บังคับ `HS256` + `iss` + `aud` + `jti` + `token_version`, ตรวจ role/version/email verification จาก PostgreSQL สดทุก request, ล็อกบัญชี 15 นาทีเมื่อล็อกอินผิด 5 ครั้ง, Refresh Token rotation แบบ atomic พร้อมตรวจ reuse/theft เพื่อ revoke ทุก session, password strength policy + async Argon2 + dummy hash ป้องกัน timing side-channel
- **Upload & File Integrity**: ลบ raw-bytes fallback, ใช้ `image::ImageReader` พร้อม `Limits` (`8192×8192`, `64 MB`), ตรวจ `is_safe_upload_url` + canonical path prefix + DB reference-count check (`is_upload_still_referenced`) ก่อนลบไฟล์จากดิสก์
- **Web BFF & Headers**: `validateProxyPath()` allowlist + `verifyCsrfOrigin()` (`Origin`/`Referer`/`Sec-Fetch-Site`) + Body limit/Content-Type guards บน `/api/proxy/[...path]` และ `/api/auth/*`, `safeJsonLd()`, Pure-DOM Leaflet popups (ไร้ HTML interpolation), `sanitizeInternalLink()`, CSP/HSTS/COOP/XFO/XCTO/Referrer-Policy/Permissions-Policy, และ `/uploads` sandbox CSP
- **Container & Supply Chain**: `Backend/Dockerfile` (`bfapp`) & `Frontend/Dockerfile` (`nextjs`) รันแบบ non-root, `docker-compose.yml` ผูก DB/Mailpit เฉพาะ `127.0.0.1` + `no-new-privileges:true`, ลบ `zod` ที่ไม่ได้ใช้และอัปเกรด `vitest@5.1.2` / `jsdom@31.3.0` (`npm audit`: **0 vulnerabilities**)
- **Automated & Live Pentest**:
  - `Backend/tests/security_pentest.rs` (**17 attack vectors**, รันบน DB แยก `bfproperty_test`) **4/4 passed**
  - `Frontend/src/__tests__/security.test.ts` **5/5 passed**
  - Live Black-Box Pentest (`:8080`, `:3000`, `:8090`) **35/35 checks passed**

---

## 13. ระบบแชท Real-Time (WebSocket Hub & Single-Use Ticket Auth — v2.2)

- **Database Migration (`20260104000004_realtime_chat.sql`)**:
  - `chat_rooms`: `UNIQUE (property_id, buyer_id)`, `CHECK (buyer_id <> seller_id)`, `last_message_preview`, `last_message_at`, trigger `trg_chat_rooms_updated_at`
  - `chat_messages`: `room_id` CASCADE, `sender_id`, `body` (`1..2000`), `read_at`, index สำหรับนับ unread อย่างรวดเร็ว
  - Seed ข้อมูลสนทนาเดโมอัตโนมัติ (idempotent) ระหว่าง `admin@bf-property.com` (ผู้ซื้อ) กับ `demo@bf-property.com` (ผู้ขาย) บนประกาศ `grand-residence-sukhumvit` (3 ข้อความภาษาไทย)
- **WebSocket Hub (`Backend/src/services/chat_hub.rs`)**:
  - **Single-use ticket** อายุ 30 วินาที (เก็บใน memory capped `10,000` รายการ), ใช้แล้วลบทิ้งทันที (replay → `401`)
  - จำกัดสูงสุด **5 sockets/user**, **max frame 8,192 bytes**, และ rate limit **20 commands / 10 วินาที**
  - รองรับ Events: `connected`, `message`, `typing`, `read`, `presence`, `pong`, `error` และ Client Commands: `send_message`, `typing`, `mark_read`, `ping`
- **CSWSH & Authorization (`Backend/src/handlers/chat.rs`)**:
  - ตรวจ header `Origin` เทียบ `CORS_ORIGINS` ก่อนอัปเกรด WebSocket (origin แปลกปลอม → `403`)
  - ตรวจ `token_version` / บัญชีจาก PostgreSQL สด และอนุญาตเฉพาะ `buyer_id`/`seller_id` ของห้อง (outsider BOLA → `403`, self-chat → `400`, hidden listing `status=4` → `404`)
  - เมื่ออีกฝ่ายออฟไลน์ ระบบสร้าง in-app notification ให้อัตโนมัติ
- **Endpoints (`OpenAPI 2.2.0`)**:
  - `POST /api/v1/chat/rooms`, `GET /api/v1/chat/rooms`, `GET /api/v1/chat/rooms/{id}/messages`, `POST /api/v1/chat/rooms/{id}/messages`, `POST /api/v1/chat/rooms/{id}/read`, `POST /api/v1/chat/ws-ticket`, `GET /api/v1/chat/ws?ticket=<opaque>`
- **Next.js Integration (`Frontend/src/components/ChatClient.tsx`, `/chat`)**:
  - เพิ่ม `'chat'` ใน `ALLOWED_PROXY_PREFIXES` (`bff-helpers.ts`) และเพิ่ม `ws://localhost:8080 wss:` ใน CSP `connect-src` (`next.config.ts`)
  - Exponential backoff reconnect (`1s → 15s`), heartbeat ping ทุก `25s`, REST fallback และแสดงผลข้อความผ่าน React JSX (XSS-safe)
- **ผลทดสอบล่าสุด v2.2**:
  - **Backend**: `clippy -D warnings` **0 warnings** · `cargo test` (`bfproperty_test`) **38/38 passed** (30 unit + 3 `api_integration` + 1 `chat_realtime` TCP WS E2E + 4 `security_pentest`)
  - **Frontend**: `npm audit --audit-level=moderate` **0 vulnerabilities** · `tsc --noEmit` **0 errors** · Vitest **29/29 passed** · `next build` **30 routes clean**
  - **Live Verification**: `test_live_chat_ws.py` **12/12 passed** (รวม tunnel ผ่าน `:8090` proxy) · `run_live_pentest.py` **36/36 passed**

---

## 14. Rich Chat Upgrades, Agent Profiles, Market Benchmark, 360° Tour & Dynamic OG PNG (v2.3)

### 14.1 Database Migration (`20260105000005_v2_3_chat_and_growth.sql`)
- ขยาย `chat_messages`: เพิ่ม `message_type` (`'text' | 'image' | 'location' | 'viewing_card'`), `metadata JSONB`
- เพิ่ม 3 ตารางใหม่: `user_blocks` (`PK (blocker_id, blocked_id)`), `chat_reports` (พร้อม trigger `trg_chat_reports_updated_at`), `push_subscriptions` (จำกัดสูงสุด 10 devices/user + trigger)
- ขยาย `users`: `bio`, `agency_name`, `license_no`, `is_verified_agent`, `response_rate`
- ขยาย `properties`: `is_featured`, `featured_until`, `virtual_tour_url`, `video_tour_url` + indexes สำหรับ Featured sort และ filter
- Demo seed (`Backend/src/db.rs`): ตั้ง `demo@bf-property.com` เป็น `is_verified_agent = TRUE` (`BF Premier Realty` / `TH-RE-2026-0881`), ตั้ง `grand-residence-sukhumvit` และ `thonglor-sky-loft-for-rent` เป็น Featured 60 วัน และเพิ่มการ์ดนัดชมตัวอย่าง (`viewing_card`) ในห้องแชทเดโมแบบ idempotent

### 14.2 v2.3 API & WebSocket Extensions (`OpenAPI 2.3.0`)
- **Rich Chat**: `GET /chat/rooms/{id}/messages?q=` (uses `escape_like_pattern`), `POST /chat/rooms/{id}/messages` (`validate_rich_message` caps `metadata` ≤ 2048 B, checks `is_safe_upload_url`), `PATCH /chat/rooms/{id}/messages/{msg_id}/viewing` (self-confirm → `403`, broadcasts WS `message_updated`), `GET/POST/DELETE /chat/blocks`, `POST /chat/rooms/{id}/report`
- **Push Devices**: `GET/POST /notifications/devices`, `DELETE /notifications/devices/{id}`
- **Agents & Market**: `GET /agents` (zero PII/email projection), `GET /agents/{id}`, `GET /properties/{id_or_slug}/market-stats`, `GET /reference/price-estimate`, `POST /properties/{id}/boost` (max 2 active boosts for standard users)
- **Admin Moderation**: `PATCH /admin/properties/{id}/feature`, `PATCH /admin/users/{id}/verify-agent`, `GET/PATCH /admin/chat-reports`
- **Tour URLs & Uploads**: เพิ่ม `'chat'` category ใน `sanitize_category` / `is_safe_upload_url` และเพิ่ม `is_safe_tour_url()` (HTTPS เท่านั้น, ป้องกัน traversal/injection)

### 14.3 Next.js Web Hardening & Dynamic OG Image (`next/og`)
- `next.config.ts`: เพิ่ม `frame-src 'self' https://www.youtube-nocookie.com https://www.youtube.com https://player.vimeo.com https://my.matterport.com https://kuula.co` ใน CSP
- `src/lib/bff-helpers.ts`: เพิ่ม `'agents'` ใน `ALLOWED_PROXY_PREFIXES`
- `src/lib/property-helpers.ts`: อนุญาต `chat` ใน `/uploads/` regex และเพิ่ม `isSafeExternalHttps()` / `getSafeTourEmbedUrl()` (แปลง YouTube watch/`youtu.be` เป็น `youtube-nocookie.com/embed/...` และปฏิเสธ `javascript:` / `http://` / host แปลกปลอม)
- `src/app/properties/[slug]/opengraph-image.tsx`: Node.js runtime `ImageResponse` (1200×630 PNG) โหลด `public/fonts/line-seed/LINESeedSansTH-{Regular,Bold}.ttf` ผ่าน `fs.readFileSync` เพื่อให้ Satori เรนเดอร์อักษรไทยคมชัด 100%

### 14.4 ผลตรวจสอบล่าสุด v2.3
- **Backend**: `clippy --all-targets -- -D warnings` **0 errors, 0 warnings** · `cargo test` (`bfproperty_test`) **40/40 passed** (31 unit + 3 `api_integration` + 1 `chat_realtime` + 4 `security_pentest` + 1 `v2_3_features`) · `cargo build` **clean**
- **Frontend**: `npm audit --audit-level=moderate` **0 vulnerabilities** · `tsc --noEmit` **0 errors** · Vitest **32/32 passed** (6 files) · `next build` **33 routes clean**
- **Live Verification**: `test_live_chat_ws.py` **20/20 passed** (รวม viewing card `message_updated`, `?q=`, block/unblock, `/agents`, `/market-stats`, Dynamic OG PNG `200 image/png` 190,744 B) · `run_live_pentest.py` **36/36 passed**



---

## 15. Social Media Share Tracking, Agent Certificate OG & Configurable Bank Rates (v2.4)

### 15.1 Database Migration (`20260105000006_v2_4_social_share_and_bank_rates.sql`)
- เพิ่มคอลัมน์ `properties.share_count BIGINT NOT NULL DEFAULT 0`
- สร้างตาราง `property_shares (id, property_id, user_id, channel, created_at)` พร้อม index `idx_property_shares_property`
- สร้างตาราง `bank_interest_rates (id, code UNIQUE, name_th, name_en, brand_color, mrr_rate, promo_rate_3y, effective_rate, max_ltv_percent, max_term_years, note_th, note_en, is_active, sort_order, created_at, updated_at)` พร้อม trigger `set_updated_at()`
- Seed ข้อมูลธนาคารไทย 8 แห่งแบบ idempotent (`ON CONFLICT (code) DO NOTHING`): `GHB`, `GSB`, `KTB`, `KBANK`, `SCB`, `BBL`, `BAY`, `TTB`

### 15.2 Rust API Endpoints (OpenAPI `2.4.0`)
- `POST /api/v1/properties/{id}/share` (rate-limited): ตรวจ allowlist ของ `channel` (`facebook`, `line`, `x`, `whatsapp`, `telegram`, `copy_link`, `copy_caption`, `download_card`, `native`), เพิ่ม `share_count` เฉพาะประกาศที่ไม่ใช่ private และบันทึกลง `property_shares`
- `GET /api/v1/properties/mine/analytics`: คืนค่า `total_shares` และ `share_count` รายประกาศ
- `GET /api/v1/reference/bank-rates`: คืนรายการธนาคารที่ `is_active = TRUE` เรียงตาม `sort_order ASC, code ASC`
- `GET/POST /api/v1/admin/bank-rates` และ `PUT/DELETE /api/v1/admin/bank-rates/{id}` (`AdminUser` เท่านั้น): ตรวจ `code` (ASCII alphanumeric/`_`/`-`), `brand_color` (`#RRGGBB`), ช่วงอัตราดอกเบี้ย `0.0..=25.0` (finite), LTV `10..=110`, ระยะกู้ `1..=45` ปี พร้อมบันทึก `security_audit_logs` (`admin.bank_rate.{create,update,delete}`)

### 15.3 Next.js SSR Web (`src/lib/social-share.ts`, `SocialShareModal`, `agents/[id]/opengraph-image.tsx`)
- `buildSocialShareUrls()` ตรวจ `isValidShareUrl()` และสร้าง HTTPS URL ที่ encode ถูกต้องสำหรับ LINE, Facebook, X, WhatsApp, Telegram (เปิดด้วย `noopener,noreferrer`)
- `src/app/agents/[id]/opengraph-image.tsx`: Node.js runtime `ImageResponse` (1200×630 PNG) ใช้ฟอนต์ `LINESeedSansTH-{Regular,Bold}.ttf` เรนเดอร์การ์ด Verified Agent Certificate (ไม่ดึง dynamic font ภายนอก)
- `LoanCalculator.tsx`: รับ `initialBankRates` จาก SSR (`fetchBankRates()`), มีโหมด `3Y Promo` / `Long-Term`, ข้อมูล MRR/LTV/Term, คำเตือนเงินดาวน์ขั้นต่ำตาม LTV และตาราง `Compare All Banks`
- `AdminClient.tsx`: เพิ่มแท็บ `bankRates` สำหรับ CRUD ธนาคารและ toggle เปิด-ปิดการแสดงผล

### 15.4 ผลตรวจสอบล่าสุด v2.4
- **Backend**: `cargo clippy --all-targets -- -D warnings` **0 errors, 0 warnings** · `cargo test` (`bfproperty_test`) **41/41 passed** (รวม `v2_4_features`) · `cargo build` **clean**
- **Frontend**: `npm audit --audit-level=moderate` **0 vulnerabilities** · `tsc --noEmit` **0 errors** · Vitest **35/35 passed** (6 files) · `next build` **34 routes clean** (รวม `/agents/[id]/opengraph-image`)
- **Live Verification**: `test_live_v2_4.py` **23/23 passed** (รวม Agent OG PNG `200 image/png` 118,293 B) · `test_live_chat_ws.py` **20/20 passed** · `run_live_pentest.py` **36/36 passed**


---

## v2.5 Technical Architecture Additions

### 1. Database Migration `20260105000007_v2_5_reviews_price_history_crm.sql`
- **`agent_reviews`**: Verified-interaction-only ratings (`1..5`), `UNIQUE (agent_id, reviewer_id)`, `updated_at` trigger.
- **`property_price_history`**: Automatic price log (`price`, `note`, `recorded_at`) written on property create and whenever `price` changes (skips duplicate unchanged price), plus idempotent backfill for existing listings.
- **`agent_leads`**: Owner-scoped CRM pipeline rows (`stage` CHECK constraint: `new`, `contacted`, `viewing`, `negotiating`, `closed`, `lost`), `budget`, `notes`, `next_follow_up`, `updated_at` trigger.
- **Total schema**: 7 migrations (`000001`–`000007`), **17 tables**.

### 2. Transit Reference & Haversine Radius Filtering
- `Backend/src/models/transit.rs` defines **43 curated Bangkok rail stations** across BTS Sukhumvit/Silom, MRT Blue/Purple/Yellow/Pink, ARL, and SRT Red lines, exposed via `GET /api/v1/reference/transit-stations`.
- `push_public_filters` supports `transit_station`, `center_lat`, `center_lng`, and `radius_km` using bounding-box pre-filtering + exact Haversine distance (`km`).
- Web `PropertyMapExplorer.tsx` implements pure-TS zoom-aware grid marker clustering, `L.circle` radius overlay, transit station pins (zoom ≥ 11), and strictly DOM-safe popups (no HTML string interpolation).

### 3. Verified Reviews, Auto Price History, Brochure QR & Agent CRM
- **Reviews**: `GET/POST /api/v1/agents/{id}/reviews` verifies prior interaction in `chat_rooms` OR `contact_inquiries` (self-review → `400`, non-interacting stranger → `403`, verified upsert → `201`). Correlated subqueries populate `avg_rating` and `review_count` on `GET /api/v1/agents/{id}`.
- **Price History & Similar Properties**: `GET /api/v1/properties/{id_or_slug}/price-history` and `GET /api/v1/properties/{id_or_slug}/similar` (same `listing_intent`, excludes self).
- **QR Code Encoder**: Zero-dependency pure-TS ISO/IEC 18004 Byte-mode ECC-L Versions 1–10 Mask 0 encoder in `Frontend/src/lib/qr-svg.ts` (exact format info `0x77c4` LSB/MSB placement) powering printable A4 fact sheets at `/properties/[slug]/brochure`.
- **CRM & `.ics` Export**: Strict owner-scoped `GET/POST /api/v1/crm/leads`, `PATCH/DELETE /api/v1/crm/leads/{id}` (IDOR → `404`), `GET /api/v1/crm/calendar`, and `GET /api/v1/crm/calendar.ics` (RFC 5545 `build_ics_calendar` with CRLF stripping & escaping, `text/calendar`).
- **BFF Proxy**: Added `'crm'` to `ALLOWED_PROXY_PREFIXES` (`src/lib/bff-helpers.ts`) and forwarded `content-disposition` header in `src/app/api/proxy/[...path]/route.ts`.
- **Financial Suite**: `Frontend/src/lib/financial.ts` implements `calculateAffordability`, `calculateLandTransferFees` (Gov Stimulus `0.01%` cap ≤ 7,000,000 THB, SBT `3.3%` vs Stamp Duty `0.5%`, 50/50 split), and `calculateRentalYield`, rendered on `/tools/financial` and inside `LoanCalculator.tsx`.
- **OpenAPI Spec**: Version **`2.5.0`** (`Backend/src/openapi.rs`).

### 4. Verified Test & Build Totals (v2.5)
- **Backend**: `cargo clippy --all-targets -- -D warnings` (0 errors/warnings), `cargo test` **45/45 passed** (33 unit + 3 `api_integration` + 1 `chat_realtime` + 4 `security_pentest` + 1 `v2_3` + 1 `v2_4` + 2 `v2_5`).
- **Frontend**: `npm audit --audit-level=moderate` (0 vulnerabilities), `tsc --noEmit` (0 errors), Vitest **42/42 passed** (6 files, incl. Preferences & Account popover tests), Next.js build **37 routes clean**.
- **Live Verification**: **44/44 v2.5 + 23/23 v2.4 + 20/20 WS/v2.3 + 36/36 HTTP pentest checks passed**.

### 5. Decluttered Navigation Shell (`AppShell.tsx` / `AppShell.module.css`)
- **Desktop (`> 1024px`)**: 4 primary links (`Home`, `Properties`, `Agents`, `Financial`), single `+ Add Listing` CTA pill, unified Preferences popover (`data-testid="prefs-menu-btn"`, grouping Language `TH/EN/ZH`, Currency `THB/USD/CNY` + live FX refresh, and Light/Dark theme), Chat/Notification badges, and Account dropdown menu (`data-testid="account-menu-btn"` consolidating `CRM`, `My Listings`, `Inquiries`, `Favorites`, `Saved Searches`, `Compare`, `Profile`, `Admin`, `Sign Out`). Supports click-outside, `Escape`, and route-change dismissal.
- **Mobile (`≤ 1024px` / `≤ 768px`)**: Compact 2-control top bar (`🌐 TH · ฿` + `☰` with unread dot), frosted Glass Drawer sheet with user card & 2-column icon tiles (`TH/EN/ZH` concise labels with zero truncation), sticky 5-tab Bottom Bar with elevated center `+` button, scroll-aware back-to-top button (`scrollY > 260`), and `@media print` hiding for clean A4 brochure output.

---

## v2.7 การตรวจประกาศและบัญชี 5 แบบ

Migration: `Backend/migrations/20260106000008_v2_7_listing_review_and_roles.sql`

### 1. สิทธิ์ของแต่ละบัญชี

| สิ่งที่ทำได้ | สมาชิก `user` | นายหน้า `agent` | เจ้าของบริษัท `agency_owner` | ผู้ตรวจสอบ `moderator` | แอดมิน `admin` |
| :--- | :---: | :---: | :---: | :---: | :---: |
| ประกาศที่เปิดอยู่พร้อมกัน (ไม่นับที่ขายแล้ว) | 5 | 100 | 100 | 5 | ไม่จำกัด |
| เพิ่มลูกค้าใน CRM และดันประกาศ | – | ✓ | ✓ | – | ✓ |
| ชวนคนเข้าทีม ดูสถิติทีม ย้ายลูกค้า | – | – | ✓ | – | – |
| ตรวจประกาศและรายงาน | – | – | – | ✓ (ยกเว้นประกาศตัวเอง) | ✓ |
| ระงับบัญชี | – | – | – | ไม่เกิน 30 วัน และระงับทีมงานไม่ได้ | ✓ |
| เปลี่ยนบทบาท ตัดสินคำขอ ตั้งค่าระบบ ลบประกาศ ดู Audit Log | – | – | – | – | ✓ |

นายหน้าที่ยืนยันตัวตนแล้วก่อนอัปเกรดจะได้บทบาท `agent` ให้อัตโนมัติ

### 2. ลำดับการตรวจประกาศ
- `properties.review_status` มี `pending`, `approved`, `rejected` และคอลัมน์ `is_public` (generated) ใช้กรองทุกหน้าที่คนทั่วไปเห็น
- ประกาศใหม่ทุกรายการเข้าคิวตรวจ ยกเว้นของแอดมินเอง ประกาศที่เผยแพร่อยู่ก่อนอัปเกรดยังอยู่บนเว็บตามเดิม ส่วนประกาศที่ตั้งเป็นส่วนตัวอยู่จะต้องผ่านการตรวจก่อนเผยแพร่
- สมาชิกที่แก้ข้อมูลสำคัญหรือปรับราคาเกิน 30% ต้องรอตรวจใหม่ ส่วนนายหน้าแก้ได้โดยประกาศไม่หลุดจากเว็บ ประกาศที่ถูกนำออกต้องตรวจใหม่เสมอ
- `PATCH /admin/properties/{id}/review` ต้องส่ง `submitted_at` ของฉบับที่อ่าน ถ้าเจ้าของแก้ระหว่างนั้นจะได้ `409` และการส่งกลับต้องมีข้อความบอกสิ่งที่ต้องแก้
- การแจ้งเตือนตามการค้นหาที่บันทึกไว้จะส่งครั้งเดียวตอนประกาศขึ้นเว็บครั้งแรก
- ปิดการตรวจได้ด้วย `LISTING_REVIEW=false`

### 3. ตารางใหม่
- `role_applications`: คำขอเป็นนายหน้าหรือเจ้าของบริษัท แอดมินเป็นคนตัดสิน เลขใบอนุญาตที่ตรวจแล้วจะแก้เองไม่ได้
- `agencies`, `agency_members`: นายหน้าต้องกดรับคำชวนก่อน เจ้าของบริษัทจึงเห็นลูกค้าใน CRM และย้ายลูกค้าได้เฉพาะภายในทีม
- `users.suspended_until`, `users.suspension_reason`: ระหว่างถูกระงับจะเข้าสู่ระบบและแชทไม่ได้ และประกาศต้องผ่านการตรวจใหม่

### 4. ข้อควรรู้ตอนพัฒนาต่อ
- endpoint กลุ่มใหม่ต้องเพิ่ม prefix ใน `ALLOWED_PROXY_PREFIXES` ที่ `Frontend/src/lib/bff-helpers.ts` ไม่อย่างนั้นเว็บจะตอบ `Invalid API proxy path`
- เทสต์อยู่ที่ `Backend/tests/v2_7_review_and_roles.rs` และ `Frontend/src/__tests__/review-and-roles.test.tsx`

## v2.8 จองห้องพัก BFhotel

Migration: `Backend/migrations/20260107000009_v2_8_hotel_bookings.sql`

### 1. ใครเก็บอะไร
- BFhotel เป็นเจ้าของห้อง ราคา เงื่อนไข เงิน และสถานะการจอง BF-property ไม่คำนวณราคาเอง
- ตาราง `hotel_bookings` เก็บว่าการจองเป็นของผู้ใช้คนไหน และสถานะล่าสุดที่โรงแรมบอก (`reservation` เป็น JSONB)
- รูปสลิปและเลขบัญชีรับเงินคืนส่งต่อให้โรงแรมเท่านั้น ไม่เก็บไว้ที่ BF-property

### 2. การคุยกับโรงแรม
- `hotel_client.rs` เรียก `{BFHOTEL_API_URL}/api/v1/partner` พร้อม header `X-Partner-Key`
- error แบบ `503 SERVICE_UNAVAILABLE` แปลว่าไม่รู้ว่าโรงแรมทำรายการไปแล้วหรือยัง ส่วน error อื่นแปลว่าโรงแรมปฏิเสธ
- `id` ของการจองสร้างจากฝั่งเว็บหรือแอป และใช้เป็นเลขอ้างอิงที่โรงแรม ส่งซ้ำด้วย `id` เดิมจึงไม่เกิดการจองซ้ำ
- ราคาที่ลูกค้าเห็นถูกส่งไปด้วยเสมอ ถ้าราคาหรือยอดคืนเงินเปลี่ยน โรงแรมตอบ `409`

### 3. สถานะและการแจ้งเตือน
- `SENDING` คือรอคำตอบจากโรงแรม ถ้าเกิน 10 นาทีแล้วโรงแรมไม่มีรายการนี้จะเป็น `FAILED` นอกนั้นเป็นสถานะของ BFhotel
- ทุก 1 นาที API ถามโรงแรมว่ามีการจองไหนเปลี่ยนบ้าง แล้วแจ้งเตือนในเว็บและทางอีเมล ตำแหน่งล่าสุดเก็บใน `system_settings` ชื่อ `hotel_sync_cursor`
- หนึ่งบัญชีมีการจองที่ยังไม่จ่ายมัดจำได้ไม่เกิน 3 รายการ

### 4. ข้อควรรู้ตอนพัฒนาต่อ
- `GET /system/status` มี `hotels_enabled` ให้เว็บและแอปใช้ตัดสินว่าจะแสดงเมนูโรงแรมหรือไม่
- รูปห้องมาจากเว็บอื่น ถ้าโรงแรมเปลี่ยนที่เก็บรูป ให้เพิ่มใน `HOTEL_IMAGE_ORIGINS` แล้ว build เว็บใหม่
- เทสต์อยู่ที่ `Backend/tests/v2_8_hotel_bookings.rs` (มี BFhotel จำลองในตัว) และ `Frontend/src/__tests__/hotels.test.tsx`

## v2.9 แจ้งเตือน อีเมล และบัญชี

Migration: `Backend/migrations/20260108000010_v2_9_push_and_mail.sql` เป็นต้นไป

### 1. ข้อความแจ้งเตือน
- ข้อความทุกแบบอยู่ใน `services/notice.rs` เป็นภาษาไทยและอังกฤษ (คนที่ใช้เว็บภาษาจีนจะได้ภาษาอังกฤษ) ใช้ร่วมกันทั้งในเว็บ อีเมล และแจ้งเตือนถึงเครื่อง
- ภาษาเก็บใน `users.locale` เว็บและแอปส่งมาที่ `PUT /users/me/locale` เมื่อเข้าสู่ระบบหรือเปลี่ยนภาษา
- เพิ่มแบบใหม่: เพิ่มใน `enum Notice` แล้วเรียก `notification_service::notify`

### 2. แจ้งเตือนถึงเครื่อง
- แถวใหม่ใน `notifications` มี `push_pending` และปลุกตัวส่งด้วย `LISTEN bf_push` ถ้า API ปิดอยู่ แถวจะรอไว้ส่งตอนเปิด
- เบราว์เซอร์ใช้ Web Push (RFC 8291, 8292) กุญแจ VAPID สร้างเองตอนเปิดครั้งแรกและเก็บใน `app_secrets` จึงอยู่ในไฟล์สำรองด้วย ถ้ากุญแจหาย ผู้ใช้ต้องกดเปิดแจ้งเตือนใหม่
- แอปมือถือใช้ FCM HTTP v1 เมื่อมี `FCM_SERVICE_ACCOUNT_FILE`
- ส่งไปได้เฉพาะโฮสต์ของผู้ให้บริการแจ้งเตือนที่รู้จัก รายชื่ออยู่ใน `utils/web_push.rs`
- `GET /notifications/push-config` บอกกุญแจสำหรับเบราว์เซอร์ และบอกว่าเปิดฝั่งแอปไว้หรือไม่

### 3. อีเมล
- อีเมลส่งอยู่เบื้องหลัง คนกดปุ่มไม่ต้องรอ
- ลิงก์ในอีเมลใส่ค่าลับไว้หลัง `#` ค่านี้จึงไม่ไปถึง log ของเซิร์ฟเวอร์
- แชทที่ยังไม่อ่านเกิน 10 นาทีของคนที่ไม่ได้เปิดแจ้งเตือนถึงเครื่อง จะส่งอีเมล 1 ฉบับต่อห้อง จนกว่าเจ้าตัวจะเปิดอ่าน
- จดหมายข่าวส่งให้เฉพาะอีเมลที่กดยืนยันแล้ว ตาม `NEWSLETTER_WEEKDAY`

### 4. ลบบัญชี
- `POST /auth/delete-account` ต้องส่งรหัสผ่าน ทำงานใน `services/account_service.rs`
- แถวใน `users` ยังอยู่แต่ว่างเปล่า และมี `deleted_at` เพราะแชท ข้อความสอบถาม และรีวิวของคนอื่นอ้างถึง
- ประกาศเหลือแถวว่างที่ไม่มีใครเห็น เพราะแชทของผู้ซื้อผูกอยู่กับประกาศ
- ตารางใหม่ที่เก็บข้อมูลส่วนตัว ต้องเพิ่มใน `FORGET` หรือ `CLEAR` และในหน้า `/privacy`

### 5. ประกาศที่เก่าแล้ว และแผนผังเว็บ
- `properties.confirmed_at` คือวันที่เจ้าของยืนยันล่าสุด การแก้ประกาศหรือเปลี่ยนสถานะนับเป็นการยืนยันด้วย
- `asked_at` มีค่าเมื่อกำลังรอคำตอบ ถ้า `status = 4` และยังมี `asked_at` แปลว่าระบบซ่อนให้ ไม่ใช่เจ้าของซ่อนเอง
- `GET /properties/sitemap` คืน slug ของประกาศที่เผยแพร่ทั้งหมด ใช้สร้าง `/sitemap.xml`

### 6. ดันประกาศแบบเสียเงิน
- `boost_orders` เก็บคำสั่งซื้อ: `waiting` → `checking` → `paid` หรือ `rejected` (ส่งสลิปใหม่ได้) ประกาศหนึ่งมีรายการที่ยังเปิดอยู่ได้ทีละรายการ
- `utils/promptpay.rs` สร้างข้อความ QR สลิปเก็บในฐานข้อมูล เปิดดูได้เฉพาะแอดมิน และสลิปรูปเดียวกันใช้ซ้ำไม่ได้
- `GET /system/status` มี `boost_price` เฉพาะตอนเปิดขาย

### 7. ทีมงานเข้าด้วยบัญชี BF-HRM
- `GET /api/auth/hrm` ของเว็บพาไปที่ BF-HRM พร้อมค่า state ในคุกกี้ BF-HRM ส่งกลับมาที่ `/auth/hrm#ticket=...` แล้วเว็บแลกตั๋วผ่าน `POST /auth/hrm` ของ API รหัสผ่านจึงไม่ผ่านระบบนี้
- `services/staff_service.rs` สร้างบัญชีครั้งแรก และทุก 30 วินาทีปรับบทบาทกับเซสชันให้ตรงกับ BF-HRM ถ้า BF-HRM ไม่ตอบ จะไม่เปลี่ยนอะไร
- บัญชีที่มี `users.hrm_employee_id` ไม่มีรหัสผ่านที่นี่ ขอรีเซ็ตรหัสผ่านไม่ได้ และเปลี่ยนบทบาทที่นี่ไม่ได้

### 8. ข้อควรรู้ตอนพัฒนาต่อ
- งานที่ทำซ้ำตามเวลาอยู่ใน `services/jobs.rs`
- เทสต์อยู่ที่ `Backend/tests/v2_9_alerts_and_mail.rs` ซึ่งมี SMTP จำลอง เบราว์เซอร์จำลองที่ถอดรหัสแจ้งเตือนได้ `v2_9_delete_account.rs`, `v2_9_listings.rs` และ `v2_9_staff_from_hrm.rs`

## v2.10 ดูแลห้องเช่า

Migration: `Backend/migrations/20260113000015_v2_10_rentals.sql`

### 1. ใครเห็นอะไร
- `rentals` คือสัญญาหนึ่งฉบับ เห็นได้เฉพาะเจ้าของกับผู้เช่าที่รับคำเชิญแล้ว คนอื่นได้ 404 รวมถึงแอดมิน
- เจ้าของเชิญผู้เช่าด้วยลิงก์ `/rentals/join#code=...` ใช้ได้ครั้งเดียวใน 14 วัน ฐานข้อมูลเก็บเฉพาะ hash ของรหัส
- ไฟล์สัญญา สลิป และรูปแจ้งซ่อมเก็บในฐานข้อมูล จึงไม่มีลิงก์สาธารณะ

### 2. บิล
- สถานะ: `draft` → `waiting` → `checking` → `paid` หรือ `rejected` (ส่งสลิปใหม่ได้) และ `cancelled`
- `services/jobs.rs` ออกบิลเมื่อถึง `next_bill_on` แล้วเลื่อนไปเดือนถัดไป บิลที่ยกเลิกจึงไม่กลับมาเอง
- ห้องที่คิดตามมิเตอร์จะได้ `draft` ก่อน เจ้าของเห็นคนเดียวจนกว่าจะกรอกเลขมิเตอร์และกดส่ง
- อัตราต่อหน่วยเก็บเป็นสตางค์ ยอดปัดเป็นบาทเต็ม สูตรในเว็บ (`lib/rentals.ts`) ต้องตรงกับ `rental_bill_service.rs`
- QR ใช้เลขพร้อมเพย์ของเจ้าของห้อง เงินไม่ผ่าน BF-property และสลิปรูปเดียวกันใช้ซ้ำไม่ได้
- เตือนผู้เช่าก่อนครบกำหนด 1 วัน และอีกครั้งเมื่อเลยกำหนด เตือนเจ้าของก่อนหมดสัญญา 30 วัน

### 3. ข้อควรรู้ตอนพัฒนาต่อ
- ฟอร์มที่ส่งไฟล์ผ่านเว็บ ต้องอยู่ใน `isUploadPath` ของ `lib/bff-helpers.ts` ไม่อย่างนั้น proxy จะอ่านเป็น JSON
- เทสต์อยู่ที่ `Backend/tests/v2_10_rentals.rs` และ `Frontend/src/__tests__/rentals.test.tsx`
