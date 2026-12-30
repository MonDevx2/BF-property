<div align="center">

# BF-property

**Modern full-stack real estate platform powered by Rust, PostgreSQL 17, and Next.js 16 SSR**

[![Rust](https://img.shields.io/badge/Rust-Axum%200.8-0f2d5c?logo=rust&logoColor=white)](Backend/Cargo.toml)
[![PostgreSQL](https://img.shields.io/badge/PostgreSQL-17-336791?logo=postgresql&logoColor=white)](docker-compose.yml)
[![Next.js](https://img.shields.io/badge/Next.js-16.5%20SSR-000000?logo=next.js&logoColor=white)](Frontend/package.json)
[![OpenAPI](https://img.shields.io/badge/OpenAPI-3.1%20Swagger-0d9488?logo=swagger&logoColor=white)](Backend/src/openapi.rs)
[![Tests](https://img.shields.io/badge/Tests-67%2F67%20Passing-16a34a)](#testing--quality-checks)
[![Security](https://img.shields.io/badge/OWASP%20Pentest-20%2F20%20Fixed-059669)](docs/SECURITY_PENTEST_REPORT.md)
[![CI](https://img.shields.io/badge/CI-GitHub%20Actions-2088FF?logo=githubactions&logoColor=white)](.github/workflows/ci.yml)
[![License](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

100% local-first · Native PostgreSQL Auth (no Firebase / no Facebook Login) · Real-time THB/USD/CNY FX · LINE Seed Sans TH typography · Copyright-free architectural illustrations

[Preview](#preview) · [Documentation](#documentation) · [Quick Start](#quick-start) · [Configuration](#configuration) · [API](#api-overview) · [Testing](#testing--quality-checks)

</div>

---

## Preview

![BF-property Web Preview](docs/screenshots/web_home.png)

## Documentation

User guides and developer technical documentation are intentionally separated:

| Audience | Markdown | PDF (Thai) |
| :--- | :--- | :--- |
| **End Users** (Search, Loan Calculator, 100% Complete Listing Wizard, My Properties) | [docs/USER_MANUAL.md](docs/USER_MANUAL.md) | [docs/BF-property-Web-User-Manual-TH.pdf](docs/BF-property-Web-User-Manual-TH.pdf) |
| **Developers & DevOps** (Architecture, DB Schema, Auth, Security, FX Service, API Reference) | [docs/TECHNICAL_DOCS.md](docs/TECHNICAL_DOCS.md) | [docs/BF-property-Web-API-Technical-Docs-TH.pdf](docs/BF-property-Web-API-Technical-Docs-TH.pdf) |
| **Security & Pentest Report** (OWASP Top 10 / API Top 10 Audit, 20 Fixes, Live Pentest) | [docs/SECURITY_PENTEST_REPORT.md](docs/SECURITY_PENTEST_REPORT.md) | — |
| **Interactive API Docs** | Swagger UI | `http://localhost:8080/docs` (OpenAPI 3.1, disabled in prod) |

> Companion mobile application: [`MonDevx2/BF-property-Mobile`](https://github.com/MonDevx2/BF-property-Mobile) (Flutter 3.50 / Dart 3.14).

---

## Key Features

- **Property Discovery & 2-Tier Filtering**: Search across all 77 Thai provinces by type, keyword, price range, size, family size, bedrooms/bathrooms/parking, furnished status, and sort order.
- **Real-Time Currency Conversion (`THB` / `USD` / `CNY`)**: Live rates fetched via `open.er-api.com` (primary) and `frankfurter.dev` (secondary) with 600s caching, fallback safety, and instant UI refresh.
- **Multilingual & Themeable UI**: `TH` / `EN` / `ZH` localization, Light / Dark themes, and self-hosted **LINE Seed Sans TH** typography (SIL OFL 1.1).
- **Interactive Maps & Mortgage Calculator**: OpenStreetMap via Leaflet, Google Maps handoff, tenure presets (`15/20/25/30` years), and principal-vs-interest breakdown bar.
- **Complete Listing Lifecycle**: 3-step create/edit wizard (type, specs, condo project/building, amenities, interactive map pin/GPS, nearby places, exterior/interior photo uploads up to 5 per category ≤ 5 MB), status updates, buyer inquiries, and deletion.
- **Native PostgreSQL Authentication**: Email/password registration with **Argon2id** hashing, short-lived **JWT** access tokens, rotating opaque refresh tokens, and Next.js **HttpOnly cookie** BFF proxy (zero third-party OAuth/Firebase).

---

## Architecture

```mermaid
flowchart LR
  Browser["Web Browser"] --> Next["Next.js 16.5 SSR + BFF\n(Port 3000 · HttpOnly Cookies)"]
  Mobile["Flutter 3.50 Mobile"] --> Api["Rust API · Axum 0.8 + SQLx 0.8\n(Port 8080 · /api/v1 · /docs)"]
  Next -->|"/api/proxy/* & /uploads/*"| Api
  Api --> Pg[("PostgreSQL 17\n(Port 5432)")]
  Api --> Fx["open.er-api.com\n/ frankfurter.dev"]
  Api --> Smtp["SMTP / Mailpit\n(Port 1025 / 8025)"]
```

## Tech Stack

| Layer | Technologies |
| :--- | :--- |
| **Backend API** | Rust (2021), `axum 0.8`, `sqlx 0.8`, `tokio`, `reqwest 0.12`, `utoipa 5`, `argon2`, `jsonwebtoken`, `validator`, `lettre` |
| **Database** | PostgreSQL 17 (`pgcrypto`, SQLx auto-migrations, 8 tables) |
| **Web Frontend** | Next.js `16.5.3` (App Router SSR), React `19.3.1`, TypeScript `5.8`, Vanilla CSS, Leaflet, Zod, Vitest |
| **Typography & Assets** | Self-hosted **LINE Seed Sans TH** (`WOFF2`, SIL OFL 1.1) & copyright-free synthetic architectural illustrations |
| **Infrastructure** | Docker Compose (`postgres`, `mailpit`, `api`, `web`), `Makefile` |

## Project Structure

```text
BF-property/
├── Backend/
│   ├── Cargo.toml
│   ├── Dockerfile
│   ├── migrations/              # PostgreSQL 17 initial schema (8 tables)
│   ├── seed_assets/             # Copyright-free vector illustrations synced to uploads/seed/
│   └── src/                     # config, db, dto, handlers, middleware, models, services, utils, openapi
├── Frontend/
│   ├── next.config.ts           # Same-origin /uploads/* rewrite proxy to API
│   ├── public/
│   │   ├── fonts/line-seed/     # Self-hosted LINE Seed Sans TH WOFF2 + LICENSE.txt (SIL OFL 1.1)
│   │   └── images/              # Copyright-free hero, property type & province illustrations
│   └── src/                     # App Router SSR pages, BFF API routes, components, libs, i18n, tests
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

# 2. Start Rust API (auto-runs migrations and seeds 8 demo listings)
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
| **REST API Base** | `http://localhost:8080/api/v1` | JSON API |
| **Swagger UI (OpenAPI 3.1)** | `http://localhost:8080/docs` | Interactive API tester |
| **Health / Readiness** | `http://localhost:8080/health/ready` | Liveness & DB check |
| **Mailpit UI** | `http://localhost:8025` | Local SMTP capture (Docker Compose) |
| **Demo Account** | `demo@bf-property.com` / `Password123!` | Created when `SEED_DEMO_DATA=true` |

---

## Configuration

Copy `.env.example` to `.env`. Key variables (full reference in [docs/TECHNICAL_DOCS.md](docs/TECHNICAL_DOCS.md)):

| Variable | Default | Description |
| :--- | :--- | :--- |
| `DATABASE_URL` | `postgres://bfproperty:bfproperty@localhost:5432/bfproperty` | PostgreSQL 17 connection string |
| `JWT_SECRET` | *(change in production)* | JWT signing secret (≥ 32 chars recommended) |
| `CORS_ORIGINS` | `http://localhost:3000,http://127.0.0.1:3000,http://localhost:8080` | Allowed CORS origins |
| `SEED_DEMO_DATA` | `true` (dev) | Seed demo user & 8 sample listings |
| `RATE_LIMIT_PER_MINUTE` | `120` | Rate limit on `/api/v1/auth/*` |
| `NEXT_PUBLIC_API_URL` | `http://localhost:8080` | Client-side API origin |
| `API_INTERNAL_URL` | `http://localhost:8080/api/v1` | SSR / BFF internal API base URL |

---

## What's New in v2.2 (Real-Time Buyer–Seller Chat)

- **Instant WebSocket Chat (`/chat` & `/api/v1/chat/ws`)**: Direct real-time messaging between buyers and sellers linked to each property (`UNIQUE (property_id, buyer_id)`), with **online/offline presence**, **typing indicators**, **read receipts (`✓`/`✓✓`)**, role filters (`All`/`Buying`/`Selling`), unread header badge, exponential backoff reconnect, and offline in-app notifications.
- **Hardened WebSocket Security**: **Single-use 30-second opaque WS tickets** (`POST /chat/ws-ticket`, `401` on replay), **CSWSH `Origin` validation** (`403` on untrusted origins), strict room-participant authorization (`buyer_id`/`seller_id`), max `5` sockets/user, `8,192 B` frame cap, `20 cmds / 10s` rate limit, and XSS-safe React JSX rendering.

## What's New in v2.1

- **Buyer Experience**: Sale / Rent (`listing_intent`) with deposit & lease terms, **Map Split View** with bounding-box area search (`min_lat`/`max_lat`/`min_lng`/`max_lng`), **Property Comparison** (`/compare`, up to 3 listings), **Saved Searches**, and **In-App Notifications** (new match & **Price Drop** alerts with `last_price` tracking).
- **Conversion, Trust & SEO**: **Viewing Appointments** & **Two-Way Inquiry Messaging** (`/inquiries`), **Owner Analytics Dashboard** (`/my-properties` KPI cards + view chart), **Verified Listings** badge, **Report Listing** abuse queue, **Email Verification**, and dynamic **OpenGraph / Twitter Card / JSON-LD `RealEstateListing` / `sitemap.xml` / `robots.txt`**.
- **Admin Backoffice & Production**: Full 5-tab `/admin` panel (`AdminUser` RBAC — demo: `admin@bf-property.com` / `Admin123!`), pure-Rust **server-side image resizing (`≤1600px`) & `480px` thumbnail generation** (`image 0.25`), standalone Next.js runner (`scripts/start-standalone.mjs`), and **GitHub Actions CI** (`.github/workflows/ci.yml`).

## API Overview

Base path: `/api/v1` (interactive spec at `/docs` · OpenAPI 2.2.0).

- **Auth & Verification**: `POST /auth/{register,login,refresh,logout,forgot-password,reset-password,request-email-verification,verify-email}`, `PUT /auth/change-password`
- **Users**: `GET/PUT /users/me`, `POST /users/me/avatar`
- **Properties & Analytics**: `GET/POST /properties` (supports `listing_intent`, `verified_only`, `min_lat/max_lat/min_lng/max_lng`), `GET /properties/{recommended,mine,mine/analytics,{id_or_slug}}`, `PUT/DELETE /properties/{id}`, `PATCH /properties/{id}/status`, `POST /properties/{id}/report`
- **Real-Time Chat (WebSocket & REST)**: `POST/GET /chat/rooms`, `GET/POST /chat/rooms/{id}/messages`, `POST /chat/rooms/{id}/read`, `POST /chat/ws-ticket`, `GET /chat/ws?ticket=<opaque>`
- **Uploads**: `POST /uploads/images?category=outside|inside|avatars` (magic-byte validated + resized ≤ 1600px + 480px `_thumb.*`)
- **Favorites, Alerts & Inquiries**: `GET/POST/DELETE /favorites`, `GET/POST/DELETE /saved-searches`, `GET /notifications`, `PATCH /notifications/{id}/read`, `POST /notifications/read-all`, `GET/POST /properties/{id}/inquiries`, `GET /inquiries/mine`, `GET/POST /inquiries/{id}/replies`, `PATCH /inquiries/{id}/appointment`
- **Admin (`role=admin`)**: `GET /admin/overview`, `GET /admin/users`, `PATCH /admin/users/{id}/role`, `GET /admin/properties`, `PATCH /admin/properties/{id}/verify`, `DELETE /admin/properties/{id}`, `GET/PATCH /admin/reports`, `GET /admin/audit-logs`, `PUT /admin/system/settings`
- **Reference & System**: `GET /reference/{exchange-rates,provinces,options}`, `POST /subscriptions`, `GET /health`, `GET /health/ready`, `GET /api/v1/system/status`

---

## Testing & Quality Checks

```bash
# Backend: unit + PostgreSQL integration + WS E2E + pentest tests and strict Clippy
cd Backend && DATABASE_URL=postgres://bfproperty:bfproperty@localhost:5432/bfproperty_test cargo test && cargo clippy --all-targets -- -D warnings

# Frontend: dependency audit, TypeScript check, Vitest suite, and production SSR build
cd Frontend && npm audit --audit-level=moderate && npm run typecheck && npm test && npm run build
```

Latest verified results:
- **Backend**: `cargo test` **38/38 passed** (30 unit + 3 Postgres integration + 1 `chat_realtime` TCP WS E2E + 4 `security_pentest` covering 17 vectors) · `clippy` **0 errors, 0 warnings**
- **Frontend**: `npm audit --audit-level=moderate` **0 vulnerabilities** · `tsc --noEmit` **0 errors** · Vitest **29/29 passed** · Next.js standalone build **30 routes clean**
- **Live Verification (`:8080`, `:3000`, `:8090`)**: **36/36 HTTP black-box pentest checks passed** + **12/12 live 2-party WebSocket checks passed** — see [docs/SECURITY_PENTEST_REPORT.md](docs/SECURITY_PENTEST_REPORT.md)

---

## Branching & Releases

- `master` — Current BF-property v2.1 release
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
