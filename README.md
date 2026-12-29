# BF-property v2

Modernized full-stack real estate platform running **100% locally** without Firebase or Facebook Login.

- **คู่มือการใช้งานฉบับภาษาไทย (พร้อมภาพหน้าจอ)**: [docs/USER_MANUAL.md](docs/USER_MANUAL.md)

![BF-property Web Preview](docs/screenshots/web_home.png)

## Architecture

- **Backend API (`Backend/`)**: Rust (`axum 0.8`, `sqlx 0.8`, `tokio`, `utoipa` OpenAPI 3.1 / Swagger UI)
- **Database**: PostgreSQL 17 (managed locally via Docker Compose)
- **Authentication**: Native email/password registration stored in PostgreSQL (`users` table) using **Argon2id** hashing, **JWT** access tokens, and rotating opaque refresh tokens (zero Facebook/Google/Firebase OAuth dependency)
- **Web GUI (`Frontend/`)**: Next.js 16 (App Router, SSR, TypeScript, Vanilla CSS design system, Vitest)
- **Mobile App**: See `BF-property-Mobile` repository (`feat/flutter-v2-full-features`)

## Git Branches

- `master` — Original legacy React 17 + Firebase codebase (untouched)
- `feat/rust-postgres-api` — Rust Axum + PostgreSQL 17 backend & Docker setup
- `feat/nextjs-ssr-web` — Next.js 16 SSR web application & Vitest suite
- `feat/modernize-v2` — Integrated full-stack branch combining API + Web

## Quick Start (Local Development)

### Option A: Run Postgres in Docker + API & Web locally

```bash
# 1. Start PostgreSQL 17
docker compose up -d postgres

# 2. Run Rust API (auto-runs migrations + seeds 8 demo listings)
cd Backend
cargo run

# 3. Run Next.js 16 SSR Web App (new terminal)
cd Frontend
npm install
npm run dev
```

Or using `make`:
- `make db` — start PostgreSQL
- `make api` — run Rust API (`http://localhost:8080`)
- `make web` — run Next.js SSR (`http://localhost:3000`)
- `make test` — run Rust + Vitest suites

### Option B: Full Docker Compose

```bash
docker compose up --build -d
```

## Local URLs & Demo Account

- **Web App (Next.js SSR)**: http://localhost:3000
- **API Base URL**: http://localhost:8080/api/v1
- **Swagger UI (OpenAPI 3.1)**: http://localhost:8080/docs
- **Health / Readiness**: http://localhost:8080/health/ready
- **Mailpit UI (when using docker-compose)**: http://localhost:8025
- **Demo Account**: `demo@bf-property.com` / `Password123!`

## Testing

```bash
# Rust API unit + PostgreSQL integration tests
cd Backend && cargo test && cargo clippy --all-targets -- -D warnings

# Next.js typecheck, Vitest unit/component tests, production SSR build
cd Frontend && npm run typecheck && npm test && npm run build
```

## API Highlights (`/api/v1`)

- `POST /auth/register`, `POST /auth/login`, `POST /auth/refresh`, `POST /auth/logout`
- `POST /auth/forgot-password`, `POST /auth/reset-password`, `PUT /auth/change-password`
- `GET/PUT /users/me`, `POST /users/me/avatar`
- `GET /properties`, `GET /properties/recommended`, `GET /properties/mine`, `GET /properties/{id_or_slug}`
- `POST /properties`, `PUT /properties/{id}`, `PATCH /properties/{id}/status`, `DELETE /properties/{id}`
- `POST /uploads/images` (JPEG/PNG/WebP magic-byte validated, max 5 MB)
- `GET /favorites`, `POST/DELETE /favorites/{property_id}`
- `POST/GET /properties/{id}/inquiries`, `POST /subscriptions`
- `GET /reference/provinces` (all 77 Thai provinces), `GET /reference/options`

## License

MIT License
