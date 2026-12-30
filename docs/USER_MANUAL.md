# คู่มือการใช้งาน BF-property v2 (Web & Rust API)

คู่มือฉบับนี้สรุปสถาปัตยกรรม การติดตั้งและรันบนเครื่อง Local ระบบแปลงค่าเงิน **THB / USD / CNY แบบเรียลไทม์** และขั้นตอนการใช้งานทุกฟีเจอร์ของระบบ **BF-property v2** ทั้งฝั่งเว็บ (**Next.js 16 SSR**) และฝั่ง API (**Rust Axum 0.8 + PostgreSQL 17**) โดยทำงานได้ **100% บน Local** ไม่พึ่งพา Firebase และยกเลิกการเข้าสู่ระบบด้วย Facebook/Google ทั้งหมด

- **ดาวน์โหลดคู่มือฉบับ PDF (ภาษาไทย)**: [BF-property-Web-API-User-Manual-TH.pdf](BF-property-Web-API-User-Manual-TH.pdf)
- **หมายเหตุด้านลิขสิทธิ์ภาพ**: รูปบ้าน คอนโด ทาวน์เฮาส์ ภาพ Hero และภาพจังหวัดตัวอย่างทั้งหมดในระบบถูกแทนที่ด้วย **ภาพประกอบสถาปัตยกรรมแบบเวกเตอร์ที่สร้างขึ้นใหม่ 100%** ไม่มีรูปถ่ายจริง ไม่มีลายน้ำ และไม่ติดลิขสิทธิ์

---

## 1. สถาปัตยกรรมระบบ

| ชั้นระบบ | เทคโนโลยี | หน้าที่หลัก |
| :--- | :--- | :--- |
| **Backend API (`Backend/`)** | Rust (`axum 0.8`, `sqlx 0.8`, `tokio`, `reqwest`, `utoipa`) | ให้บริการ REST API (`/api/v1`), ดึงอัตราแลกเปลี่ยนเรียลไทม์ (`open.er-api.com` / `frankfurter.dev`), OpenAPI 3.1 / Swagger UI (`/docs`), อัปโหลดรูปภาพ (`/uploads`), auto-migrate และ seed ข้อมูลตัวอย่าง |
| **ฐานข้อมูล** | PostgreSQL 17 (Docker Compose) | เก็บข้อมูลผู้ใช้ (`users`), รีเฟรชโทเคน, ประกาศอสังหาฯ, รูปภาพ, รายการโปรด, ข้อความสอบถาม และข้อมูล 77 จังหวัด |
| **Authentication** | Native Email/Password (`Argon2id` + `JWT`) | สมัครสมาชิกและเก็บข้อมูลผู้ใช้ใน PostgreSQL โดยตรง หมุนเวียน refresh token ผ่าน BFF HttpOnly cookie (ไม่มี Facebook/Google/Firebase OAuth) |
| **Web GUI (`Frontend/`)** | Next.js 16.5.3 App Router (SSR), React 19, TypeScript, Vanilla CSS | เรนเดอร์ฝั่ง Server เพื่อ SEO ที่ดี รองรับ Light/Dark mode, 3 ภาษา (`TH`/`EN`/`ZH`), 3 สกุลเงินเรตสด (`THB`/`USD`/`CNY`) และ proxy `/uploads/*` แบบ same-origin |
| **Mobile App** | Flutter 3.50 / Dart 3 (`BF-property-Mobile`) | เชื่อมต่อ Rust API เดียวกัน ฟีเจอร์เทียบเท่าฝั่งเว็บ ดู branch `master` (legacy v1 เก็บไว้ที่ tag `v1-legacy`) |

---

## 2. การติดตั้งและรันบนเครื่อง Local

### วิธีที่ 1: รัน PostgreSQL ด้วย Docker + รัน API/Web ตรงบนเครื่อง

```bash
# 1. เปิดฐานข้อมูล PostgreSQL 17
docker compose up -d postgres

# 2. รัน Rust API (ทำงาน auto-migration + seed 8 ประกาศตัวอย่างเมื่อเปิด SEED_DEMO_DATA=true)
cd Backend
cargo run

# 3. รัน Next.js 16 SSR Web App (เปิดเทอร์มินัลใหม่)
cd Frontend
npm install
npm run dev
```

หรือใช้คำสั่งลัดผ่าน `Makefile`:
- `make db` — เปิด PostgreSQL
- `make api` — รัน Rust API (`http://localhost:8080`)
- `make web` — รัน Next.js SSR (`http://localhost:3000`)
- `make test` — รันชุดทดสอบทั้ง Rust และ Vitest

### วิธีที่ 2: รันทั้งหมดผ่าน Docker Compose

```bash
docker compose up --build -d
```

### พอร์ตและบัญชีทดลอง (Demo Account)

- **Web App (Next.js SSR)**: `http://localhost:3000`
- **API Base URL**: `http://localhost:8080/api/v1`
- **Swagger UI (OpenAPI 3.1)**: `http://localhost:8080/docs`
- **Live FX Endpoint**: `http://localhost:8080/api/v1/reference/exchange-rates?refresh=true`
- **Health / Readiness**: `http://localhost:8080/health/ready`
- **Mailpit UI (กรณีใช้ Docker Compose)**: `http://localhost:8025`
- **บัญชีทดลอง**: อีเมล `demo@bf-property.com` / รหัสผ่าน `Password123!`

---

## 3. ระบบแปลงค่าเงิน THB / USD / CNY แบบเรียลไทม์

- Rust API (`ExchangeRateService`) ดึงเรตสดจาก **`open.er-api.com`** (แหล่งหลัก) และ **`frankfurter.dev`** (แหล่งสำรอง) พร้อมระบบ cache 10 นาที (`ttl_seconds: 600`) และ fallback อัตโนมัติหากเครือข่ายขัดข้อง
- เรียก `GET /api/v1/reference/exchange-rates?refresh=true` เพื่อบังคับดึงเรตล่าสุด (ข้อมูลรวม `rates`, `thb_per_unit`, `source`, `is_live`, `updated_at`) และส่งค่าเรตสดเข้าไปใน `/api/v1/reference/options` ด้วย
- บนฝั่งเว็บ เมื่อเลือก **`$ USD`** หรือ **`¥ CNY`** จากแถบนำทางด้านบน ระบบจะดึงเรตล่าสุดอัตโนมัติ แสดงป้ายสถานะเรตสด (เช่น `1 USD = ฿33.98`) พร้อมปุ่มรีเฟรช และแปลงราคาทุกหน้า (การ์ดประกาศ, หน้ารายละเอียด, เครื่องคำนวณสินเชื่อ, ตัวช่วยค้นหา, หน้าสรุปการลงประกาศ) ทันที

---

## 4. ระบบสมาชิกและยืนยันตัวตน (ไม่มี Facebook Login)

BF-property v2 ย้ายระบบบัญชีผู้ใช้ทั้งหมดมาไว้ในฐานข้อมูล **PostgreSQL** (`users` table):

1. **สมัครสมาชิก (`/auth/signup`)**: กรอก **ชื่อ-นามสกุล**, **อีเมล**, **รหัสผ่าน** และ **ยืนยันรหัสผ่าน** (ระบบแฮชรหัสผ่านด้วย **Argon2id** และบันทึกใน PostgreSQL)
2. **เข้าสู่ระบบ (`/auth/signin`)**: ใช้อีเมลและรหัสผ่านในระบบเท่านั้น — **ไม่มีปุ่ม Facebook หรือ Google Login**
3. **การจัดการ Session**: Next.js BFF (`/api/auth/*`) จัดเก็บ access/refresh token ไว้ใน **HttpOnly Cookie** และหมุนเวียน refresh token อัตโนมัติเมื่อ token หมดอายุ
4. **ลืม/รีเซ็ต/เปลี่ยนรหัสผ่าน**: รองรับผ่าน `/auth/forgot-password`, `/auth/reset-password` และ `/profile/change-password`

![หน้าสมัครสมาชิกใหม่ BF-property Web](screenshots/web_signup.png)

*(หมายเหตุ: หน้า `/auth/signin` ผ่านการตรวจสอบแล้วว่ามีเฉพาะฟอร์ม Email/Password ภายในระบบและไม่มีปุ่ม Facebook/Google โดยระบบซ่อนภาพหน้าล็อกอินอัตโนมัติตามนโยบายความปลอดภัย)*

---

## 5. คู่มือการใช้งานหน้าจอหลัก (พร้อมภาพประกอบ)

### 5.1 หน้าแรก (`/`)

- แถบนำทางแสดง **active pill** ตามหน้าปัจจุบัน พร้อมตัวสลับภาษา (`TH`/`EN`/`ZH`), สกุลเงิน (`THB`/`USD`/`CNY`), ปุ่มอัปเดตเรตค่าเงินสด, และปุ่มสลับธีม Light/Dark
- **Hero Search โฉมใหม่**: แท็บเลือกประเภทอสังหาฯ (`ทุกประเภท`, `บ้านเดี่ยว`, `ทาวน์เฮาส์`, `คอนโด`) ด้านบนแถบค้นหา ช่วงราคาปรับหน่วยตามสกุลเงินที่เลือก และชิปทางลัด **ทำเลยอดนิยม** (`กรุงเทพฯ`, `เชียงใหม่`, `ชลบุรี`, `ภูเก็ต`, `เชียงราย`)
- รายการ **บ้านแนะนำสำหรับคุณ** พร้อมภาพคมชัดและปุ่มบันทึกโปรดแบบ frosted glass

![หน้าแรก BF-property Web](screenshots/web_home.png)

### 5.2 หน้าค้นหาและตัวกรอง 2 ชั้น (`/properties`)

ออกแบบใหม่เป็น **2-tier filter bar** เพื่อลดพื้นที่ฟอร์มและเห็นการ์ดประกาศได้ตั้งแต่หน้าแรก:
- **แถวหลัก**: ชิปประเภท (`ทุกประเภท`, `บ้านเดี่ยว`, `ทาวน์เฮาส์`, `คอนโด`), คำค้นหา, จังหวัด (ครบ **77 จังหวัด**), การเรียงลำดับ, ปุ่ม **ตัวกรองเพิ่มเติม** (แสดงจำนวนตัวกรองขั้นสูงที่เลือกอยู่) และปุ่ม **ใช้ตัวกรอง**
- **ลิ้นชักตัวกรองเพิ่มเติม**: ราคาต่ำสุด–สูงสุด, ขนาดพื้นที่, ขนาดครอบครัว, ห้องนอน/ห้องน้ำ/ที่จอดรถขั้นต่ำ และ **มีเฟอร์นิเจอร์พร้อมอยู่**
- แสดง **ชิปตัวกรองที่เลือก** พร้อมปุ่ม `×` เพื่อล้างทีละเงื่อนไขได้ทันที

![หน้าค้นหาและตัวกรอง](screenshots/web_search.png)

### 5.3 หน้ารายละเอียดประกาศ & การแปลงค่าเงินสด (`/properties/[slug]`)

- **Breadcrumb** ด้านบน (`หน้าแรก / ค้นหาบ้าน / ชื่อประกาศ`) พร้อมป้ายสถานะ ประเภท จำนวนผู้เข้าชม ปุ่มบันทึกโปรด และแชร์
- แกลเลอรีขนาดใหญ่แยกแท็บ **รูปภาพภายนอก / รูปภาพภายใน** พร้อมตัวนับภาพ (`1 / 2`) และภาพย่อด้านล่าง
- แสดงราคาแปลงสดตามสกุลเงินที่เลือก (เช่น **`$367,863`**) พร้อมป้ายอ้างอิงเงินบาทและเรตสด (**`≈ ฿12,500,000 · 1 USD = ฿33.98`**) และปุ่มรีเฟรชเรตในตัว

![หน้ารายละเอียดประกาศพร้อมเรตค่าเงินสด USD](screenshots/web_detail.png)

### 5.4 แผนที่ OpenStreetMap และเครื่องคำนวณสินเชื่อบ้าน

- **ที่ตั้งและแผนที่ (`Leaflet + OpenStreetMap`)**: แสดงหมุดตำแหน่งจริง จุดสังเกต และปุ่ม **เปิดใน Google Maps**
- **คำนวณสินเชื่อบ้านโฉมใหม่**: มีปุ่มลัด **ระยะเวลาแนะนำ (`15`, `20`, `25`, `30` ปี)**, สไลเดอร์เงินดาวน์/ดอกเบี้ย/ระยะเวลา, แปลงยอดเงินตามสกุลเงินที่เลือกแบบเรียลไทม์, **แถบสัดส่วนเงินต้น vs ดอกเบี้ยรวม** แบบ 2 สี (`49% / 51%`), และการ์ดแจกแจงรายละเอียดครบ 5 รายการ

![แผนที่ OpenStreetMap และเครื่องคำนวณสินเชื่อบ้าน](screenshots/web_loan_contact.png)

### 5.5 ฟีเจอร์จัดการประกาศและบัญชีผู้ใช้ (หลังเข้าสู่ระบบ)

| เส้นทาง (Route) | ฟังก์ชันการทำงาน |
| :--- | :--- |
| **`/listings/new`** | วิซาร์ดลงประกาศ **3 ขั้นตอน**: ข้อมูลหลักและสเปก → สิ่งอำนวยความสะดวก/ตำแหน่งบนแผนที่/สถานที่ใกล้เคียง → อัปโหลดรูปภาพภายนอก–ภายใน (รองรับ JPEG/PNG/WebP สูงสุด 5 MB) |
| **`/listings/[id]/edit`** | แก้ไขข้อมูลประกาศและจัดการรูปภาพเดิม |
| **`/my-properties`** | ดูประกาศของฉันทั้งหมด ค้นหา กรองตามสถานะ เปลี่ยนสถานะประกาศ (พร้อมขาย/เจรจา/ขายแล้ว/ส่วนตัว) เปิดดูข้อความสนใจ (`inquiries`) และลบประกาศ |
| **`/favorites`** | รายการประกาศโปรดที่บันทึกไว้ พร้อมปุ่มยกเลิกแบบทันที |
| **`/profile`** | ดูและแก้ไขข้อมูลส่วนตัว อัปโหลดรูปโปรไฟล์ (`avatar`) |
| **`/profile/change-password`** | เปลี่ยนรหัสผ่านเดิมเป็นรหัสผ่านใหม่ |
| **`/terms`** | ข้อตกลงและเงื่อนไขการใช้งาน |

---

## 6. เอกสาร API และ Swagger UI (`/docs`)

ระบบให้บริการ **OpenAPI 3.1** ผ่าน `utoipa` พร้อมกลุ่ม **Reference** ที่มี `GET /api/v1/reference/exchange-rates` สำหรับดึงเรตค่าเงินสด สามารถทดลองเรียกใช้และทดสอบ JWT Bearer Token ผ่านปุ่ม **Authorize** ได้ที่ `http://localhost:8080/docs`

![Swagger UI แสดงกลุ่ม Reference และ exchange-rates](screenshots/api_swagger.png)

### สรุปกลุ่ม Endpoint หลัก (`/api/v1`)

| กลุ่ม | Endpoint ตัวอย่าง | คำอธิบาย |
| :--- | :--- | :--- |
| **Auth** | `POST /auth/register`, `/login`, `/refresh`, `/logout`, `/forgot-password`, `/reset-password`, `PUT /auth/change-password` | จัดการสมาชิกและโทเคนใน PostgreSQL |
| **Users** | `GET/PUT /users/me`, `POST /users/me/avatar` | ข้อมูลโปรไฟล์และรูปประจำตัว |
| **Properties** | `GET/POST /properties`, `GET /properties/recommended`, `GET /properties/mine`, `GET /properties/{id_or_slug}`, `PUT/DELETE /properties/{id}`, `PATCH /properties/{id}/status` | ค้นหา สร้าง แก้ไข เปลี่ยนสถานะ และลบประกาศ |
| **Uploads** | `POST /uploads/images` | อัปโหลดภาพ (ตรวจ magic bytes JPEG/PNG/WebP, สูงสุด 5 MB) |
| **Favorites** | `GET /favorites`, `POST/DELETE /favorites/{property_id}` | บันทึก/ลบรายการโปรด |
| **Inquiries** | `GET/POST /properties/{id}/inquiries` | ส่งและอ่านข้อความติดต่อเจ้าของประกาศ |
| **Reference** | `GET /reference/exchange-rates?refresh=true`, `GET /reference/provinces`, `GET /reference/options` | อัตราแลกเปลี่ยนสด THB/USD/CNY, 77 จังหวัด และตัวเลือกตัวกรอง |
| **Subscriptions** | `POST /subscriptions` | สมัครรับข่าวสาร |
| **System** | `GET /system/status`, `/health`, `/health/ready` | ตรวจสอบความพร้อมของ API และฐานข้อมูล |

---

## 7. การรันชุดทดสอบอัตโนมัติ

```bash
# Rust API: Unit + PostgreSQL integration tests และ Clippy
cd Backend && cargo test && cargo clippy --all-targets -- -D warnings

# Next.js SSR Web: Typecheck, Vitest และ Production Build
cd Frontend && npm run typecheck && npm test && npm run build
```

ผลตรวจสอบล่าสุด:
- **Backend (`cargo test`)**: **21/21 ผ่าน** (19 unit + 2 Postgres integration), `clippy -D warnings` 0 errors / 0 warnings
- **Frontend (`vitest`)**: **5/5 ไฟล์ (21/21 tests) ผ่าน**, `tsc --noEmit` 0 errors, Production SSR build ผ่าน 21 dynamic routes
