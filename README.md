<div align="center">

# BF-property

**Modern full-stack real estate platform powered by Rust, PostgreSQL 17, and Next.js 16 SSR**

[![Rust](https://img.shields.io/badge/Rust-Axum%200.8-0f2d5c?logo=rust&logoColor=white)](Backend/Cargo.toml)
[![PostgreSQL](https://img.shields.io/badge/PostgreSQL-17-336791?logo=postgresql&logoColor=white)](docker-compose.yml)
[![Next.js](https://img.shields.io/badge/Next.js-16.5%20SSR-000000?logo=next.js&logoColor=white)](Frontend/package.json)
[![OpenAPI](https://img.shields.io/badge/OpenAPI-3.1%20Swagger-0d9488?logo=swagger&logoColor=white)](Backend/src/openapi.rs)
[![Tests](https://img.shields.io/badge/Tests-87%2F87%20Passing-16a34a)](#testing--quality-checks)
[![Security](https://img.shields.io/badge/OWASP%20Pentest-20%2F20%20Fixed-059669)](docs/SECURITY_PENTEST_REPORT.md)
[![CI](https://img.shields.io/badge/CI-GitHub%20Actions-2088FF?logo=githubactions&logoColor=white)](.github/workflows/ci.yml)
[![License](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

100% local-first · Native PostgreSQL Auth · Real-time Rich Chat · Financial Suite (DSR / Transfer / Yield) · 43-Station Transit & Radius Search · QR Brochure PDF · Verified Reviews & Price History · Agent CRM (.ics) · Real-time THB/USD/CNY FX · LINE Seed Sans TH

[Preview](#preview) · [Documentation](#documentation) · [Quick Start](#quick-start) · [Configuration](#configuration) · [API](#api-overview) · [Testing](#testing--quality-checks)

</div>

---

## Preview

![BF-property Web Preview](docs/screenshots/web_home.png)

## Documentation

User guides and developer technical documentation are intentionally separated:

| Audience | Markdown | PDF (Thai) |
| :--- | :--- | :--- |
| **End Users** (Search, Financial Suite, 100% Listing Wizard, QR Brochure, CRM, Rich Chat, Decluttered Navbar) | [docs/USER_MANUAL.md](docs/USER_MANUAL.md) | [docs/BF-property-Web-User-Manual-TH.pdf](docs/BF-property-Web-User-Manual-TH.pdf) |
| **Developers & DevOps** (Architecture, 17-Table DB Schema, Auth, Security, FX, v2.5 API & WS Reference) | [docs/TECHNICAL_DOCS.md](docs/TECHNICAL_DOCS.md) | [docs/BF-property-Web-API-Technical-Docs-TH.pdf](docs/BF-property-Web-API-Technical-Docs-TH.pdf) |
| **Security & Pentest Report** (OWASP Top 10 / API Top 10 Audit, 20 Fixes, v2.5 Controls, Live Pentest) | [docs/SECURITY_PENTEST_REPORT.md](docs/SECURITY_PENTEST_REPORT.md) | — |
| **Interactive API Docs** | Swagger UI | `http://localhost:8080/docs` (OpenAPI 3.1, disabled in prod) |

> Companion mobile application: [`MonDevx2/BF-property-Mobile`](https://github.com/MonDevx2/BF-property-Mobile) (Flutter 3.50 / Dart 3.14).

---

## Key Features

- **Property Discovery & 2-Tier Filtering**: Search across all 77 Thai provinces by type, keyword, price range, size, family size, bedrooms/bathrooms/parking, furnished status, Featured filter, and sort order.
- **Real-Time Currency Conversion (`THB` / `USD` / `CNY`)**: Live rates fetched via `open.er-api.com` (primary) and `frankfurter.dev` (secondary) with 600s caching, fallback safety, and instant UI refresh.
- **Multilingual & Themeable UI**: `TH` / `EN` / `ZH` localization, Light / Dark themes, and self-hosted **LINE Seed Sans TH** typography (SIL OFL 1.1).
- **Interactive Maps & Mortgage Calculator**: OpenStreetMap via Leaflet, Google Maps handoff, tenure presets (`15/20/25/30` years), and principal-vs-interest breakdown bar.
- **Complete Listing Lifecycle**: 3-step create/edit wizard (type, specs, condo project/building, amenities, interactive map pin/GPS, nearby places, exterior/interior photo uploads up to 5 per category ≤ 5 MB, 360°/video tour URLs, price estimator), status updates, 7-day Featured Boost, buyer inquiries, and deletion.
- **Native PostgreSQL Authentication**: Email/password registration with **Argon2id** hashing, short-lived **JWT** access tokens, rotating opaque refresh tokens, and Next.js **HttpOnly cookie** BFF proxy (zero third-party OAuth/Firebase).

---

## Architecture

```mermaid
flowchart LR
  Browser["Web Browser"] --> Next["Next.js 16.5 SSR + BFF\n(Port 3000 · HttpOnly Cookies · OG PNG)"]
  Mobile["Flutter 3.50 Mobile"] --> Api["Rust API · Axum 0.8 + SQLx 0.8\n(Port 8080 · /api/v1 · /docs · WS)"]
  Next -->|"/api/proxy/* & /uploads/*"| Api
  Api --> Pg[("PostgreSQL 17\n(Port 5432)")]
  Api --> Fx["open.er-api.com\n/ frankfurter.dev"]
  Api --> Smtp["SMTP / Mailpit\n(Port 1025 / 8025)"]
```

## Tech Stack

| Layer | Technologies |
| :--- | :--- |
| **Backend API** | Rust (2021), `axum 0.8`, `sqlx 0.8`, `tokio`, `reqwest 0.12`, `utoipa 5`, `argon2`, `jsonwebtoken`, `validator`, `lettre` |
| **Database** | PostgreSQL 17 (`pgcrypto`, SQLx auto-migrations `000001`–`000007`, 17 tables) |
| **Web Frontend** | Next.js `16.5.3` (App Router SSR + `next/og` Satori), React `19.3.1`, TypeScript `5.8`, Vanilla CSS, Leaflet, Vitest 5 |
| **Typography & Assets** | Self-hosted **LINE Seed Sans TH** (`WOFF2` + `TTF` for OG PNGs, SIL OFL 1.1) & copyright-free synthetic architectural illustrations |
| **Infrastructure** | Docker Compose (`postgres`, `mailpit`, `api`, `web`), `Makefile` |

## Project Structure

```text
BF-property/
├── Backend/
│   ├── Cargo.toml
│   ├── Dockerfile
│   ├── migrations/              # PostgreSQL 17 migrations (000001–000007)
│   ├── seed_assets/             # Copyright-free vector illustrations synced to uploads/seed/
│   └── src/                     # config, db, dto, handlers, middleware, models, services, utils, openapi
├── Frontend/
│   ├── next.config.ts           # CSP frame-src allowlist + same-origin /uploads/* rewrite proxy
│   ├── public/
│   │   ├── fonts/line-seed/     # Self-hosted LINE Seed Sans TH WOFF2/TTF + LICENSE.txt (SIL OFL 1.1)
│   │   └── images/              # Copyright-free hero, property type & province illustrations
│   └── src/                     # App Router SSR pages, OG PNG route, BFF API routes, components, libs, i18n, tests
├── docs/                        # Separated User Manual & Technical Docs (MD + TH PDFs + screenshots)
├── docker-compose.yml
├── Makefile
└── .env.example
```

---

## Quick Start

### Prerequisites

- **Docker** & **Docker Compose v2**
- **Rust** (stable toolchain) & Cargo *(for Option A)*
- **Node.js 22+** & npm *(for Option A)*

### Option A: Local Development (Postgres in Docker + Native API & Web)

```bash
# 1. Copy environment template and start PostgreSQL 17
cp .env.example .env
docker compose up -d postgres       # or: make db

# 2. Start Rust API (auto-runs migrations and seeds demo listings, chat, agent & featured data)
cd Backend && cargo run             # or: make api

# 3. Start Next.js 16 SSR Web App (new terminal)
cd Frontend && npm install && npm run dev   # or: make web
```

### Option B: Full Stack via Docker Compose

```bash
docker compose up --build -d
```

### Local Endpoints & Demo Credentials

| Service | URL | Notes |
| :--- | :--- | :--- |
| **Web App (Next.js SSR)** | `http://localhost:3000` | TH / EN / ZH interface |
| **REST API Base** | `http://localhost:8080/api/v1` | JSON API (OpenAPI 2.5.0) |
| **Swagger UI (OpenAPI 3.1)** | `http://localhost:8080/docs` | Interactive API tester |
| **Health / Readiness** | `http://localhost:8080/health/ready` | Liveness & DB check |
| **Mailpit UI** | `http://localhost:8025` | Local SMTP capture (Docker Compose) |
| **Verified Agent / Seller** | `demo@bf-property.com` / `Password123!` | `BF Premier Realty` (`TH-RE-2026-0881`) |
| **Admin / Buyer** | `admin@bf-property.com` / `Admin123!` | Full `/admin` moderation access |

---

## Configuration

Copy `.env.example` to `.env`. Key variables (full reference in [docs/TECHNICAL_DOCS.md](docs/TECHNICAL_DOCS.md)):

| Variable | Default | Description |
| :--- | :--- | :--- |
| `DATABASE_URL` | `postgres://bfproperty:bfproperty@localhost:5432/bfproperty` | PostgreSQL 17 connection string |
| `JWT_SECRET` | *(change in production)* | JWT signing secret (≥ 32 chars recommended) |
| `CORS_ORIGINS` | `http://localhost:3000,http://127.0.0.1:3000,http://localhost:8080` | Allowed CORS origins |
| `SEED_DEMO_DATA` | `true` (dev) | Seed demo users, listings, chat room, verified agent & featured flags |
| `RATE_LIMIT_PER_MINUTE` | `120` | Rate limit on `/api/v1/auth/*` |
| `NEXT_PUBLIC_API_URL` | `http://localhost:8080` | Client-side API origin |
| `API_INTERNAL_URL` | `http://localhost:8080/api/v1` | SSR / BFF internal API base URL |

---

## What's New in v2.5 (Financial Suite, Transit Pro, Trust/QR & Agent CRM)

- **Financial & Investor Suite (`/tools/financial`)**: 4-tab calculator combining **Mortgage + Bank Rates**, **Loan Affordability / DSR**, **Land Department Transfer Fees & Tax** (w/ Gov Stimulus `0.01%` toggle ≤ 7M THB, SBT `3.3%` vs Stamp Duty `0.5%`, 50/50 split), and **Rental Yield & ROI** (gross/net yield, monthly cash flow, payback period).
- **Transit & Map Search Pro**: **43 curated Bangkok transit stations** (BTS / MRT / ARL / SRT Red / Yellow / Pink / Purple), Haversine radius search (`transit_station`, `center_lat`, `center_lng`, `radius_km`), radius circle overlay, and pure-TS zoom-aware grid marker clustering with DOM-safe popups.
- **Trust, Price History & 1-Page Brochure PDF + QR**: Verified-interaction-only **Agent Reviews & Ratings** (checks `chat_rooms` OR `contact_inquiries`; self `400`, stranger `403`), automatic **Price History Timeline** with SVG chart, and 1-page printable A4 **Property Brochure** (`/properties/[slug]/brochure`) with zero-dependency pure-TS **ISO/IEC 18004 QR Code** SVG.
- **Agent CRM & Discovery (`/crm`)**: Owner-scoped **Lead Pipeline** (`new → contacted → viewing → negotiating → closed / lost`), quick "Add to CRM" from buyer chats, **Unified Viewing Calendar** + safe RFC 5545 **`.ics` export** (`/api/proxy/crm/calendar.ics` forwarding `content-disposition`), **Similar Properties API**, and **Recently Viewed** shelf.

## What's New in v2.4 & v2.3 (Social Share, Bank Rates, Rich Chat & Growth Suite)

- **v2.4**: Social Media Share Modal (`Facebook`, `LINE`, `X`, `WhatsApp`, `Telegram`, Copy Link) with live share counter, **Agent Certificate OG Cards** (`/agents/[id]/opengraph-image`), and **Configurable Thai Bank Mortgage Rates** (`/reference/bank-rates`, Admin CRUD `/admin/bank-rates`).
- **v2.3 — Rich Real-Time Chat**: In-chat message search (`?q=`), **image/floor-plan upload** (`?category=chat`), **location pin sharing**, interactive **viewing appointment cards** (live Confirm/Decline via WS `message_updated`, self-confirm rejected `403`), **Block/Unblock** enforcement (`403` on send), **Report User** queue (+ Admin `Chat Reports` tab), and **Push Notification device registration** (`/notifications/devices` + Web `Notification` API toggle).
- **Verified Agent Profiles (`/agents` & `/agents/[id]`)**: Public agent directory & profile pages displaying Verified Agent badge, agency (`BF Premier Realty`), license no., bio, response rate, KPI stats, and listings — with strict email/PII privacy.
- **Featured / Boosted Listings**: Owner 7-day self-boost (`POST /properties/{id}/boost`, capped at 2 active for standard users), Admin 30-day feature toggle, gold `Featured` badge, and boosted sort priority.
- **Market Price Benchmark & Estimator**: District/province price-per-unit benchmark gauge (`GET /properties/{slug}/market-stats`) and fair-price range estimator helper inside the Listing Wizard (`GET /reference/price-estimate`).
- **Dynamic OG Share Card (`next/og`)**: Server-rendered **1200×630 PNG** share cards (`/properties/[slug]/opengraph-image`) with bundled **LINE Seed Sans TH** font, price, specs, and Featured/Verified badges + in-page Share Card preview modal.
- **360° Virtual Tour & Safe Video Embed**: Interactive drag-to-pan 360° viewer + sandboxed HTTPS `iframe` allowlist (`youtube-nocookie.com`, `vimeo.com`, `my.matterport.com`, `kuula.co`) backed by CSP `frame-src` and `getSafeTourEmbedUrl()`.

## What's New in v2.2 (Real-Time Buyer–Seller Chat)

- **Instant WebSocket Chat (`/chat` & `/api/v1/chat/ws`)**: Direct real-time messaging between buyers and sellers linked to each property (`UNIQUE (property_id, buyer_id)`), with **online/offline presence**, **typing indicators**, **read receipts (`✓`/`✓✓`)**, role filters (`All`/`Buying`/`Selling`), unread header badge, exponential backoff reconnect, and offline in-app notifications.
- **Hardened WebSocket Security**: **Single-use 30-second opaque WS tickets** (`POST /chat/ws-ticket`, `401` on replay), **CSWSH `Origin` validation** (`403` on untrusted origins), strict room-participant authorization (`buyer_id`/`seller_id`), max `5` sockets/user, `8,192 B` frame cap, `20 cmds / 10s` rate limit, and XSS-safe React JSX rendering.

## What's New in v2.1

- **Buyer Experience**: Sale / Rent (`listing_intent`) with deposit & lease terms, **Map Split View** with bounding-box area search (`min_lat`/`max_lat`/`min_lng`/`max_lng`), **Property Comparison** (`/compare`, up to 3 listings), **Saved Searches**, and **In-App Notifications** (new match & **Price Drop** alerts with `last_price` tracking).
- **Conversion, Trust & SEO**: **Viewing Appointments** & **Two-Way Inquiry Messaging** (`/inquiries`), **Owner Analytics Dashboard** (`/my-properties` KPI cards + view chart), **Verified Listings** badge, **Report Listing** abuse queue, **Email Verification**, and dynamic **OpenGraph / Twitter Card / JSON-LD `RealEstateListing` / `sitemap.xml` / `robots.txt`**.
- **Admin Backoffice & Production**: Full `/admin` panel (`AdminUser` RBAC — demo: `admin@bf-property.com` / `Admin123!`), pure-Rust **server-side image resizing (`≤1600px`) & `480px` thumbnail generation** (`image 0.25`), standalone Next.js runner (`scripts/start-standalone.mjs`), and **GitHub Actions CI** (`.github/workflows/ci.yml`).

## API Overview

Base path: `/api/v1` (interactive spec at `/docs` · OpenAPI 2.5.0).

- **Auth & Verification**: `POST /auth/{register,login,refresh,logout,forgot-password,reset-password,request-email-verification,verify-email}`, `PUT /auth/change-password`
- **Users, Agents & Reviews**: `GET/PUT /users/me`, `POST /users/me/avatar`, `GET /agents`, `GET /agents/{id}`, `GET/POST /agents/{id}/reviews` (verified-interaction only)
- **Properties, Transit, History & Boost**: `GET/POST /properties` (supports `listing_intent`, `verified_only`, `featured_only`, `min_lat/max_lat/min_lng/max_lng`, `transit_station`, `center_lat/center_lng`, `radius_km`), `GET /properties/{recommended,mine,mine/analytics,{id_or_slug},{id_or_slug}/market-stats,{id_or_slug}/price-history,{id_or_slug}/similar}`, `PUT/DELETE /properties/{id}`, `PATCH /properties/{id}/status`, `POST /properties/{id}/{report,boost,share}`
- **Agent CRM & Calendar**: `GET/POST /crm/leads`, `PATCH/DELETE /crm/leads/{id}`, `GET /crm/calendar`, `GET /crm/calendar.ics` (RFC 5545 escaped)
- **Real-Time Chat (WebSocket & REST)**: `POST/GET /chat/rooms`, `GET/POST /chat/rooms/{id}/messages` (`?q=`), `PATCH /chat/rooms/{id}/messages/{msg_id}/viewing`, `POST /chat/rooms/{id}/{read,report}`, `GET/POST /chat/blocks`, `DELETE /chat/blocks/{user_id}`, `POST /chat/ws-ticket`, `GET /chat/ws?ticket=<opaque>`
- **Uploads**: `POST /uploads/images?category=outside|inside|avatars|chat` (magic-byte validated + resized ≤ 1600px + 480px `_thumb.*`)
- **Favorites, Alerts, Push & Inquiries**: `GET/POST/DELETE /favorites`, `GET/POST/DELETE /saved-searches`, `GET /notifications`, `GET/POST /notifications/devices`, `DELETE /notifications/devices/{id}`, `PATCH /notifications/{id}/read`, `POST /notifications/read-all`, `GET/POST /properties/{id}/inquiries`, `GET /inquiries/mine`, `GET/POST /inquiries/{id}/replies`, `PATCH /inquiries/{id}/appointment`
- **Admin (`role=admin`)**: `GET /admin/overview`, `GET /admin/users`, `PATCH /admin/users/{id}/{role,verify-agent}`, `GET /admin/properties`, `PATCH /admin/properties/{id}/{verify,feature}`, `DELETE /admin/properties/{id}`, `GET/POST /admin/bank-rates`, `PUT/DELETE /admin/bank-rates/{id}`, `GET/PATCH /admin/{reports,chat-reports}`, `GET /admin/audit-logs`, `PUT /admin/system/settings`
- **Reference & System**: `GET /reference/{exchange-rates,provinces,options,bank-rates,transit-stations,price-estimate}`, `POST /subscriptions`, `GET /health`, `GET /health/ready`, `GET /api/v1/system/status`

---

## Testing & Quality Checks

```bash
# Backend: unit + PostgreSQL integration + WS E2E + pentest + v2.3/v2.4/v2.5 tests and strict Clippy
cd Backend && DATABASE_URL=postgres://bfproperty:bfproperty@localhost:5432/bfproperty_test cargo test && cargo clippy --all-targets -- -D warnings

# Frontend: dependency audit, TypeScript check, Vitest suite, and production SSR build
cd Frontend && npm audit --audit-level=moderate && npm run typecheck && npm test && npm run build
```

Latest verified results (v2.5):
- **Backend**: `cargo test` **45/45 passed** (33 unit + 3 Postgres integration + 1 `chat_realtime` TCP WS E2E + 4 `security_pentest` + 1 `v2_3` + 1 `v2_4` + 2 `v2_5`) · `clippy -D warnings` **0 errors, 0 warnings**
- **Frontend**: `npm audit --audit-level=moderate` **0 vulnerabilities** · `tsc --noEmit` **0 errors** · Vitest **42/42 passed** (6 files, incl. Preferences & Account popover tests) · Next.js standalone build **37 routes clean**
- **Live Verification (`:8080`, `:3000`, `:8090`)**: **44/44 live v2.5 checks** + **23/23 live v2.4 checks** + **20/20 live WS & v2.3 checks** + **36/36 HTTP black-box pentest checks PASSED** — see [docs/SECURITY_PENTEST_REPORT.md](docs/SECURITY_PENTEST_REPORT.md)

---

## Branching & Releases

- `master` — Current BF-property v2.5 release
- `v1-legacy` (tag) — Backup snapshot of legacy React 17 + Firebase version
- Feature branches: `feat/rust-postgres-api`, `feat/nextjs-ssr-web`, `feat/modernize-v2`

## Media & Font Licenses

- **Illustrations**: All seeded property, hero, property-type, and province images are **100% synthetic, copyright-free architectural vector illustrations** (no real/copyrighted photographs).
- **Typography**: Bundled **LINE Seed Sans TH** font files are copyright LINE Corporation and distributed under the **SIL Open Font License 1.1** (`Frontend/public/fonts/line-seed/LICENSE.txt`).

## Contributing

1. Create a feature branch from `master` (e.g., `git checkout -b feat/your-feature`).
2. Keep changes focused and ensure `cargo test`, `clippy -D warnings`, `npm run typecheck`, `npm test`, and `npm run build` all pass.
3. Open a Pull Request describing your changes and attach screenshots for UI updates.

## License

MIT License — see [LICENSE](LICENSE). Third-party font assets carry their own license (`SIL OFL 1.1`).
