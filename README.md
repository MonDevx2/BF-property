# BF-property

แพลตฟอร์มซื้อ ขาย และเช่าอสังหาริมทรัพย์แบบ Full-Stack: REST API ด้วย Rust, ฐานข้อมูล PostgreSQL 17 และเว็บ Next.js 16 แบบ SSR

[![Rust](https://img.shields.io/badge/Rust-Axum%200.8-0f2d5c?logo=rust&logoColor=white)](Backend/Cargo.toml)
[![PostgreSQL](https://img.shields.io/badge/PostgreSQL-17-336791?logo=postgresql&logoColor=white)](docker-compose.yml)
[![Next.js](https://img.shields.io/badge/Next.js-16.5-000000?logo=next.js&logoColor=white)](Frontend/package.json)
[![OpenAPI](https://img.shields.io/badge/OpenAPI-3.1-0d9488?logo=swagger&logoColor=white)](Backend/src/openapi.rs)
[![CI](https://img.shields.io/badge/CI-GitHub%20Actions-2088FF?logo=githubactions&logoColor=white)](.github/workflows/ci.yml)
[![License](https://img.shields.io/badge/License-MIT-blue)](LICENSE)

[ภาพรวม](#ภาพรวม) · [ฟีเจอร์](#ฟีเจอร์หลัก) · [เริ่มต้นใช้งาน](#เริ่มต้นใช้งาน) · [การตั้งค่า](#การตั้งค่า) · [API](#api-โดยสรุป) · [ทดสอบ](#การทดสอบและ-build) · [เอกสาร](#เอกสารประกอบ)

---

## ภาพรวม

BF-property เป็นเว็บประกาศอสังหาริมทรัพย์ครอบคลุม 77 จังหวัด ผู้ซื้อค้นหาและเปรียบเทียบประกาศ คำนวณสินเชื่อ และคุยกับผู้ขายได้แบบเรียลไทม์ ส่วนผู้ขายและนายหน้าลงประกาศ ติดตามลูกค้าผ่าน CRM และดูสถิติประกาศของตัวเองได้

ระบบทำงานบนเครื่องตัวเองได้ทั้งหมด (local-first) และไม่พึ่ง Firebase หรือ OAuth ภายนอก การยืนยันตัวตนเก็บใน PostgreSQL โดยตรง แอปมือถือที่ใช้ API ชุดเดียวกันอยู่ที่ [BF-property-Mobile](https://github.com/MonDevx2/BF-property-Mobile)

## ภาพตัวอย่าง

![หน้าแรกของ BF-property](docs/screenshots/web_home.png)

| ค้นหาบนแผนที่ | Financial Suite | แชทผู้ซื้อกับผู้ขาย |
| :---: | :---: | :---: |
| ![Map](docs/screenshots/web_map_split.png) | ![Financial](docs/screenshots/web_financial_suite.png) | ![Chat](docs/screenshots/web_chat.png) |

## ฟีเจอร์หลัก

**สำหรับผู้ซื้อและผู้เช่า**
- ค้นหาประกาศ 77 จังหวัด กรองตามประเภท ราคา ขนาด จำนวนห้อง ที่จอดรถ และสถานะเฟอร์นิเจอร์ ทั้งแบบขายและเช่า
- ค้นหาบนแผนที่ (OpenStreetMap + Leaflet) ตามกรอบพื้นที่ หรือตามรัศมีจากสถานีรถไฟฟ้า 43 สถานี (BTS, MRT, ARL, SRT)
- เปรียบเทียบประกาศได้สูงสุด 3 รายการ, บันทึกการค้นหา และรับแจ้งเตือนเมื่อมีประกาศใหม่หรือราคาลด
- แจ้งเตือนถึงเบราว์เซอร์และแอปแม้ปิดหน้าเว็บอยู่ อีเมลเป็นภาษาไทยหรืออังกฤษตามที่ผู้ใช้เลือก และจดหมายข่าวรายสัปดาห์
- Financial Suite 4 แบบ: ผ่อนบ้านเทียบดอกเบี้ยธนาคาร, ความสามารถในการกู้ (DSR), ค่าโอนและภาษีที่กรมที่ดิน, ผลตอบแทนการปล่อยเช่า (Yield/ROI)
- ดูประวัติราคา รีวิวนายหน้า (เฉพาะคนที่เคยติดต่อจริง) และพิมพ์โบรชัวร์ A4 พร้อม QR Code
- แสดงราคาเป็น THB, USD หรือ CNY ตามอัตราแลกเปลี่ยนล่าสุด

**จองห้องพัก BFhotel**
- ค้นหาห้องว่างตามวันและจำนวนคน เห็นราคารวม มัดจำ และเงื่อนไขก่อนจอง
- จอง จ่ายมัดจำด้วย QR พร้อมเพย์ของโรงแรม ส่งสลิป และยกเลิกพร้อมดูยอดเงินคืนได้ในหน้าเดียว
- แจ้งเตือนเมื่อโรงแรมยืนยัน ยกเลิก ไม่รับสลิป หรือคืนเงิน

**สำหรับผู้ขายและนายหน้า**
- ลงประกาศผ่านฟอร์ม 3 ขั้นตอน: ข้อมูลทรัพย์, ปักหมุดแผนที่, อัปโหลดรูปภายนอกและภายใน (หมวดละไม่เกิน 5 รูป รูปละไม่เกิน 5 MB), ลิงก์ทัวร์ 360° หรือวิดีโอ
- ดันประกาศ (Featured Boost) 7 วัน และดูสถิติการเข้าชมในหน้า My Properties
- CRM ติดตามลูกค้า (new → contacted → viewing → negotiating → closed/lost) พร้อมปฏิทินนัดดูทรัพย์ และ Export ไฟล์ `.ics`
- โปรไฟล์นายหน้าที่ผ่านการยืนยัน พร้อมเลขใบอนุญาตและสถิติการตอบกลับ

**ดูแลห้องเช่า**
- เก็บสัญญา ออกบิลค่าเช่า ค่าน้ำ และค่าไฟทุกเดือน ผู้เช่าจ่ายด้วย QR พร้อมเพย์เข้าเจ้าของห้องโดยตรงแล้วแนบสลิป
- ผู้เช่าแจ้งซ่อมพร้อมรูป เจ้าของนัดวันซ่อมและตอบกลับได้ มีเตือนก่อนครบกำหนดจ่ายและก่อนหมดสัญญา

**แชทเรียลไทม์**
- แชทผ่าน WebSocket ผูกกับประกาศแต่ละรายการ แสดงสถานะออนไลน์ กำลังพิมพ์ และอ่านแล้ว
- ส่งรูปหรือแปลนห้อง แชร์ตำแหน่ง และส่งการ์ดนัดดูทรัพย์ให้อีกฝ่ายกดยืนยันได้
- บล็อกหรือรายงานผู้ใช้ได้ และเชื่อมต่อด้วย ticket ใช้ครั้งเดียว อายุ 30 วินาที

**ผู้ดูแลระบบและความปลอดภัย**
- ประกาศใหม่ต้องผ่านการตรวจก่อนขึ้นเว็บ ถ้าไม่ผ่านจะส่งกลับพร้อมบอกสิ่งที่ต้องแก้
- บัญชี 5 แบบ: สมาชิก นายหน้า เจ้าของบริษัทนายหน้า ผู้ตรวจสอบ และแอดมิน สมัครเป็นนายหน้าได้จากหน้าบัญชี
- หน้า `/agency` ให้เจ้าของบริษัทนายหน้าชวนคนเข้าทีม ดูสถิติรวม และย้ายลูกค้าระหว่างกัน
- หน้า `/admin` สำหรับจัดการผู้ใช้ ยืนยันนายหน้าและประกาศ ตรวจรายงาน ตั้งค่าอัตราดอกเบี้ยธนาคาร และดู Audit Log
- รหัสผ่านเข้ารหัสด้วย Argon2id, ใช้ JWT อายุสั้นคู่กับ refresh token ที่หมุนเวียน และฝั่งเว็บเก็บ token ใน HttpOnly cookie
- ผ่านการตรวจตาม OWASP Top 10 และ API Top 10 แก้ไขแล้ว 20 รายการ (ดู [รายงาน](docs/SECURITY_PENTEST_REPORT.md))

## เทคโนโลยีที่ใช้

| ส่วน | เทคโนโลยี |
| :--- | :--- |
| Backend API | Rust 2021, `axum 0.8`, `sqlx 0.8`, `tokio`, `reqwest 0.12`, `utoipa 5`, `argon2`, `jsonwebtoken`, `validator`, `lettre`, `image 0.25` |
| ฐานข้อมูล | PostgreSQL 17 (`pgcrypto`), SQLx migrations `000001`–`000008`, 27 ตาราง |
| เว็บ | Next.js 16.5 (App Router, SSR, `next/og`), React 19, TypeScript 5.8, Vanilla CSS, Leaflet, Vitest |
| อัตราแลกเปลี่ยน | `open.er-api.com` (หลัก), `frankfurter.dev` (สำรอง), cache 600 วินาที |
| ฟอนต์ | LINE Seed Sans TH (โฮสต์เอง, SIL OFL 1.1) |
| Infrastructure | Docker Compose (`postgres`, `mailpit`, `api`, `web`), Makefile, GitHub Actions |

## โครงสร้างโปรเจค

```mermaid
flowchart LR
  Browser["Web Browser"] --> Next["Next.js 16 SSR + BFF<br/>:3000 · HttpOnly Cookie"]
  Mobile["Flutter Mobile"] --> Api["Rust API · Axum 0.8<br/>:8080 · /api/v1 · WS"]
  Next -->|"/api/proxy/*"| Api
  Api --> Pg[("PostgreSQL 17<br/>:5432")]
  Api --> Fx["open.er-api.com / frankfurter.dev"]
  Api --> Smtp["SMTP / Mailpit<br/>:1025"]
```

```text
BF-property/
├── Backend/
│   ├── migrations/        # PostgreSQL migrations 000001–000007
│   ├── seed_assets/       # ภาพประกอบสำหรับข้อมูลตัวอย่าง
│   └── src/               # config, db, dto, handlers, middleware, models, services, utils, openapi
├── Frontend/
│   ├── public/            # ฟอนต์ LINE Seed Sans TH และภาพประกอบ
│   └── src/               # หน้า SSR, OG image, BFF API routes, components, i18n, tests
├── docs/                  # คู่มือผู้ใช้, เอกสารเทคนิค, รายงานความปลอดภัย, PDF และ screenshots
├── docker-compose.yml
├── Makefile
└── .env.example
```

## เริ่มต้นใช้งาน

### สิ่งที่ต้องมี
- Docker และ Docker Compose v2
- Rust (stable) และ Node.js 22 ขึ้นไป ถ้าจะรันแบบแยกบริการ

### ติดตั้งและรัน

**วิธีที่ 1: รันทั้งระบบด้วย Docker Compose**
```bash
cp .env.example .env
docker compose up --build -d
```

**วิธีที่ 2: รันแยกบริการ (PostgreSQL ใน Docker, API และเว็บบนเครื่อง)**
```bash
cp .env.example .env
docker compose up -d postgres            # หรือ make db

cd Backend && cargo run                  # หรือ make api  (รัน migration และใส่ข้อมูลตัวอย่างให้อัตโนมัติ)
cd Frontend && npm ci && npm run dev   # หรือ make web  (เปิดอีกเทอร์มินัล)
```

| บริการ | URL |
| :--- | :--- |
| เว็บ | `http://localhost:3000` |
| REST API | `http://localhost:8080/api/v1` |
| Swagger UI | `http://localhost:8080/docs` (ปิดในโหมด production) |
| Health check | `http://localhost:8080/health/ready` |
| Mailpit | `http://localhost:8025` |

### เปิดใช้จริงบนเซิร์ฟเวอร์

```bash
scripts/server.sh init your-domain.com   # สร้าง .env.production พร้อมค่าลับใหม่ แล้วเติมค่า SMTP
scripts/server.sh up                     # เปิดทั้งระบบพร้อม HTTPS และการสำรองข้อมูลทุกคืน
```

ขั้นตอนเต็มอยู่ใน [docs/DEPLOY.md](docs/DEPLOY.md)

### บัญชีทดสอบ

| อีเมล | รหัสผ่าน | บทบาท |
| :--- | :--- | :--- |
| `demo@bf-property.com` | `Password123!` | นายหน้าที่ยืนยันแล้ว / ผู้ขาย (BF Premier Realty) |
| `admin@bf-property.com` | `Admin123!` | ผู้ดูแลระบบ / ผู้ซื้อ |

> บัญชีเหล่านี้สร้างขึ้นเมื่อ `SEED_DEMO_DATA=true` ใช้สำหรับทดสอบเท่านั้น

## การตั้งค่า

คัดลอก `.env.example` เป็น `.env` แล้วแก้ค่าที่ต้องการ ตัวแปรหลักมีดังนี้

| ตัวแปร | ค่าเริ่มต้น | คำอธิบาย |
| :--- | :--- | :--- |
| `DATABASE_URL` | `postgres://bfproperty:bfproperty@localhost:5432/bfproperty` | การเชื่อมต่อ PostgreSQL |
| `JWT_SECRET` | *(ค่าสำหรับ dev)* | คีย์เซ็น JWT ควรยาวอย่างน้อย 32 ตัวอักษร และต้องเปลี่ยนก่อนขึ้น production |
| `JWT_ACCESS_EXPIRES_SECS` | `3600` | อายุ access token (วินาที) |
| `JWT_REFRESH_EXPIRES_DAYS` | `30` | อายุ refresh token (วัน) |
| `CORS_ORIGINS` | `http://localhost:3000,...` | Origin ที่อนุญาต |
| `APP_ENV` | `production` (`.env.example` ตั้งเป็น `development`) | ถ้าไม่ตั้ง API จะเปิดในโหมด production ซึ่งบังคับ `JWT_SECRET` และห้ามข้อมูลตัวอย่าง |
| `SEED_DEMO_DATA` | `true` | ใส่ผู้ใช้ ประกาศ และแชทตัวอย่าง |
| `RATE_LIMIT_PER_MINUTE` | `120` | จำกัดจำนวนคำขอที่ `/api/v1/auth/*` |
| `WEB_PROXY_SECRET` | *(ว่าง)* | ตั้งค่าเดียวกันทั้ง API และเว็บ เพื่อแยกโควตาคำขอตามผู้ใช้เว็บแต่ละคน ใช้เมื่อเว็บอยู่หลัง reverse proxy ที่เติม `X-Forwarded-For` |
| `API_BIND` / `WEB_BIND` | `127.0.0.1` | ที่อยู่ที่ Docker Compose เปิดให้เข้า ตั้งเป็น `0.0.0.0` ถ้าต้องการเปิดจากเครื่องอื่น |
| `LISTING_REVIEW` | `true` | ตรวจประกาศก่อนขึ้นเว็บ ตั้งเป็น `false` ถ้าต้องการให้ประกาศขึ้นทันที |
| `API_PORT` / `WEB_PORT` / `POSTGRES_PORT` | `8080` / `3000` / `5432` | port ที่ Docker Compose เปิด เปลี่ยนได้ถ้าชนกับโปรเจกต์อื่น |
| `BFHOTEL_API_URL` / `BFHOTEL_API_KEY` | *(ว่าง)* | เปิดการจองห้องพัก BFhotel ดู[วิธีเชื่อมกับ BFhotel](#เชื่อมกับ-bfhotel) |
| `HRM_API_URL` / `HRM_SERVICE_KEY` / `HRM_WEB_URL` | *(ว่าง)* | ให้ทีมงานเข้าหลังบ้านด้วยบัญชี BF-HRM ดู[วิธีตั้งค่า](docs/DEPLOY.md#ให้ทีมงานเข้าหลังบ้านด้วยบัญชี-bf-hrm) |
| `HOTEL_IMAGE_ORIGINS` | `https://images.unsplash.com` | เว็บที่เก็บรูปห้องของโรงแรม คั่นด้วยเว้นวรรค มีผลตอน build เว็บ |
| `UPLOAD_DIR` | `./uploads` | โฟลเดอร์เก็บรูปที่อัปโหลด |
| `SMTP_HOST` / `SMTP_PORT` | *(ว่าง)* / `1025` | เซิร์ฟเวอร์ส่งอีเมล (ใช้ Mailpit ตอนพัฒนา) |
| `SMTP_USER` / `SMTP_PASS` / `SMTP_FROM` | *(ว่าง)* / *(ว่าง)* / `noreply@bf-property.local` | บัญชีของผู้ให้บริการส่งอีเมล และที่อยู่ผู้ส่ง |
| `SITE_URL` | `http://localhost:3000` | ที่อยู่เว็บที่คนพิมพ์เข้า ใช้ในลิงก์ของอีเมล sitemap การ์ดแชร์ และ QR ของโบรชัวร์ |
| `SUPPORT_EMAIL` | `support@bf-property.local` | อีเมลที่แสดงท้ายเว็บ |
| `NEWSLETTER_WEEKDAY` | *(ว่าง)* | วันที่ส่งจดหมายข่าว 1 คือวันจันทร์ 7 คือวันอาทิตย์ เว้นว่างถ้าไม่ส่ง |
| `LISTING_CHECK_DAYS` | `60` | ถามเจ้าของว่าประกาศยังว่างอยู่ไหมทุกกี่วัน ไม่ตอบใน 14 วันจะซ่อนประกาศ ตั้ง `0` ถ้าไม่ถาม |
| `BOOST_PROMPTPAY_ID` / `BOOST_PRICE` | *(ว่าง)* | บัญชีพร้อมเพย์และราคา (บาท ต่อ 7 วัน) ของการดันประกาศ ถ้าเว้นว่าง นายหน้าดันได้ฟรี |
| `FCM_SERVICE_ACCOUNT_FILE` | *(ว่าง)* | ไฟล์กุญแจ Firebase สำหรับแจ้งเตือนในแอปมือถือ การแจ้งเตือนบนเว็บไม่ต้องใช้ |
| `NEXT_PUBLIC_API_URL` | `http://localhost:8080` | ที่อยู่ API ฝั่งเบราว์เซอร์ |
| `API_INTERNAL_URL` | `http://localhost:8080/api/v1` | ที่อยู่ API สำหรับ SSR และ BFF |

รายการทั้งหมดอยู่ใน [docs/TECHNICAL_DOCS.md](docs/TECHNICAL_DOCS.md)

### เชื่อมกับ BFhotel

BF-property เรียก BFhotel ผ่าน [BF-API-GATEWAY](https://github.com/MonDevx2/BF-API-GATEWAY) ถ้าไม่ตั้งค่า เมนูโรงแรมจะไม่แสดง และส่วนอื่นทำงานตามปกติ

1. ฝั่ง BFhotel ตั้ง `PARTNER_API_KEY` เป็นค่าสุ่มอย่างน้อย 32 ตัวอักษร เช่นจาก `openssl rand -hex 32`
2. ฝั่ง BF-property ใส่ใน `.env`

   ```env
   BFHOTEL_API_URL=http://bf-gateway:8090/hotel
   BFHOTEL_API_KEY=ค่าเดียวกับ PARTNER_API_KEY
   ```

   ถ้ารัน API นอก Docker ใช้ `http://localhost:8090/hotel`
3. เปิดระบบใหม่ แล้วเมนู **โรงแรม** จะขึ้นบนเว็บและในแอป

ถ้าเปิดทั้งสองระบบบนเครื่องเดียวกัน ให้เปลี่ยน port ของระบบใดระบบหนึ่งก่อน เพราะค่าเริ่มต้นซ้ำกัน

## API โดยสรุป

Base path: `/api/v1` ดูสเปกแบบโต้ตอบได้ที่ `/docs`

| กลุ่ม | Endpoints หลัก |
| :--- | :--- |
| Auth | `POST /auth/{register,login,refresh,logout,forgot-password,reset-password,verify-email}`, `PUT /auth/change-password` |
| ผู้ใช้และนายหน้า | `GET/PUT /users/me`, `POST /users/me/avatar`, `GET /agents`, `GET /agents/{id}`, `GET/POST /agents/{id}/reviews` |
| ประกาศ | `GET/POST /properties`, `GET /properties/{id_or_slug}`, `PUT/DELETE /properties/{id}`, `PATCH /properties/{id}/status`, `POST /properties/{id}/{report,boost,share}`, `GET /properties/{id_or_slug}/{market-stats,price-history,similar}` |
| CRM | `GET/POST /crm/leads`, `PATCH/DELETE /crm/leads/{id}`, `GET /crm/calendar`, `GET /crm/calendar.ics` |
| แชท | `POST/GET /chat/rooms`, `GET/POST /chat/rooms/{id}/messages`, `POST /chat/ws-ticket`, `GET /chat/ws?ticket=...`, `GET/POST /chat/blocks` |
| ทีมนายหน้าและการสมัคร | `POST /role-applications`, `GET /role-applications/mine`, `GET/PUT /agency`, `POST /agency/members`, `DELETE /agency/members/{user_id}`, `GET /agency/invitations`, `POST /agency/invitations/{agency_id}`, `GET /agency/leads`, `POST /agency/leads/{id}/transfer` |
| อัปโหลด | `POST /uploads/images?category=outside\|inside\|avatars\|chat` |
| รายการโปรด แจ้งเตือน และสอบถาม | `/favorites`, `/saved-searches`, `/notifications`, `/properties/{id}/inquiries`, `/inquiries/{id}/replies` |
| โรงแรม | `GET /hotels`, `GET /hotels/search`, `GET/POST /hotel-bookings`, `GET /hotel-bookings/{id}`, `GET /hotel-bookings/{id}/{promptpay-qr,cancellation-quote}`, `POST /hotel-bookings/{id}/{slips,cancel}` |
| ห้องเช่า | `GET/POST /rentals`, `GET/PUT/DELETE /rentals/{id}`, `POST /rentals/{id}/{end,invite,files,bills,repairs}`, `DELETE /rentals/{id}/tenant`, `POST /rentals/invitations/{look,accept}`, `GET/PUT/DELETE /rental-bills/{id}`, `GET/POST /rental-bills/{id}/slip`, `POST /rental-bills/{id}/{decide,paid}`, `PATCH /rental-repairs/{id}` |
| ผู้ดูแลระบบ | `/admin/overview`, `/admin/users`, `/admin/properties`, `/admin/bank-rates`, `/admin/reports`, `/admin/chat-reports`, `/admin/audit-logs`, `/admin/role-applications`, `PATCH /admin/properties/{id}/review`, `PATCH /admin/users/{id}/suspend` |
| ข้อมูลอ้างอิง | `GET /reference/{exchange-rates,provinces,options,bank-rates,transit-stations,price-estimate}`, `GET /health`, `GET /health/ready` |

## การทดสอบและ Build

```bash
# Backend: unit, integration (PostgreSQL), WebSocket E2E, pentest และ Clippy
cd Backend
DATABASE_URL=postgres://bfproperty:bfproperty@localhost:5432/bfproperty_test cargo test
cargo clippy --all-targets -- -D warnings

# Frontend: ตรวจ dependency, type check, Vitest และ production build
cd Frontend
npm audit --audit-level=moderate && npm run typecheck && npm test && npm run build
```

ผลล่าสุด (v2.7): `cargo test` ผ่าน 55/55, Clippy ไม่มี warning และ Vitest ผ่าน 46/46

## Release อัตโนมัติ

ทุกครั้งที่ merge เข้า `master` GitHub Actions จะรันเทสต์ build แล้วออก Release ใหม่ให้เอง โดยเริ่มที่ v2.5.0 ถ้ามีขั้นตอนไหนไม่ผ่านจะไม่ออก Release ส่วน Pull Request จะรันแค่เทสต์กับ build

| ข้อความ commit | เลขเวอร์ชันที่เพิ่ม |
| :--- | :--- |
| `feat!:` หรือมี `BREAKING CHANGE:` | major เช่น v1.2.3 เป็น v2.0.0 |
| `feat:` | minor เช่น v1.2.3 เป็น v1.3.0 |
| อื่น ๆ | patch เช่น v1.2.3 เป็น v1.2.4 |

ไฟล์ใน Release: API สำหรับ Linux x64, เว็บแบบ standalone (รันด้วย `node server.js`) และเอกสาร PDF

ถ้าจะใช้เว็บจาก Release กับเซิร์ฟเวอร์จริง ให้ตั้ง repository variable ชื่อ `API_URL` ก่อน เว็บใน Release จะใช้ค่านี้แทน `http://localhost:8080` และตอนรันให้ตั้ง `API_INTERNAL_URL` กับ `SITE_URL` ด้วย ถ้าใช้ Docker ให้ทำตาม [docs/DEPLOY.md](docs/DEPLOY.md) แทน

## เอกสารประกอบ

| เอกสาร | Markdown | PDF |
| :--- | :--- | :--- |
| ภาพรวมโปรเจค | [README.md](README.md) | [BF-property-README-TH.pdf](docs/BF-property-README-TH.pdf) |
| คู่มือผู้ใช้ | [USER_MANUAL.md](docs/USER_MANUAL.md) | [BF-property-Web-User-Manual-TH.pdf](docs/BF-property-Web-User-Manual-TH.pdf) |
| เปิดใช้จริง สำรอง และกู้คืน | [DEPLOY.md](docs/DEPLOY.md) | — |
| เอกสารเทคนิค | [TECHNICAL_DOCS.md](docs/TECHNICAL_DOCS.md) | [BF-property-Web-API-Technical-Docs-TH.pdf](docs/BF-property-Web-API-Technical-Docs-TH.pdf) |
| รายงานความปลอดภัย | [SECURITY_PENTEST_REPORT.md](docs/SECURITY_PENTEST_REPORT.md) | — |
| API แบบโต้ตอบ | Swagger UI | `http://localhost:8080/docs` |

## ประวัติเวอร์ชัน

| เวอร์ชัน | การเปลี่ยนแปลงหลัก |
| :--- | :--- |
| v2.8 | ค้นหาและจองห้องพัก BFhotel ผ่าน BF-API-GATEWAY |
| v2.7 | ตรวจประกาศก่อนขึ้นเว็บ, บัญชี 5 แบบ, สมัครเป็นนายหน้า, ทีมนายหน้า, ระงับบัญชีชั่วคราว |
| v2.5 | Financial Suite 4 แบบ, ค้นหาตามรัศมีสถานีรถไฟฟ้า, ประวัติราคา, รีวิวนายหน้า, โบรชัวร์ QR, Agent CRM และ `.ics`, ปรับ Navbar |
| v2.4 | แชร์ไปโซเชียล 5 ช่องทาง, การ์ด OG ของนายหน้า, ตั้งค่าอัตราดอกเบี้ยธนาคารไทย |
| v2.3 | แชทแบบ rich (รูป ตำแหน่ง การ์ดนัด), บล็อกและรายงานผู้ใช้, โปรไฟล์นายหน้า, Featured listing, ทัวร์ 360° |
| v2.2 | แชทผู้ซื้อกับผู้ขายผ่าน WebSocket พร้อม ticket ใช้ครั้งเดียว |
| v2.1 | ขายและเช่า, ค้นหาบนแผนที่, เปรียบเทียบ, นัดดูทรัพย์, หน้า Admin, ย่อรูปฝั่งเซิร์ฟเวอร์, CI |
| v1 (`v1-legacy`) | เวอร์ชันเดิม React 17 + Firebase |

## โปรเจคที่เกี่ยวข้อง

- [BF-property-Mobile](https://github.com/MonDevx2/BF-property-Mobile): แอป Flutter ที่ใช้ API ชุดนี้

## สัญญาอนุญาต

โค้ดเผยแพร่ภายใต้ [MIT License](LICENSE) ภาพประกอบทั้งหมดเป็นภาพเวกเตอร์ที่สร้างขึ้นเอง ไม่ใช่ภาพถ่ายที่มีลิขสิทธิ์ ฟอนต์ LINE Seed Sans TH เป็นลิขสิทธิ์ของ LINE Corporation ภายใต้ SIL Open Font License 1.1
