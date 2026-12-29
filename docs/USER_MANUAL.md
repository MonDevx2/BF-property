# คู่มือการใช้งาน BF-property v2 (Web & Rust API)

คู่มือฉบับนี้สรุปสถาปัตยกรรม การติดตั้งและรันบนเครื่อง Local และขั้นตอนการใช้งานทุกฟีเจอร์ของระบบ **BF-property v2** ทั้งฝั่งเว็บ (**Next.js 16 SSR**) และฝั่ง API (**Rust Axum 0.8 + PostgreSQL 17**) โดยทำงานได้ **100% บน Local** ไม่พึ่งพา Firebase และยกเลิกการเข้าสู่ระบบด้วย Facebook/Google ทั้งหมด

---

## 1. สถาปัตยกรรมระบบ

| ชั้นระบบ | เทคโนโลยี | หน้าที่หลัก |
| :--- | :--- | :--- |
| **Backend API (`Backend/`)** | Rust (`axum 0.8`, `sqlx 0.8`, `tokio`, `utoipa`) | ให้บริการ REST API (`/api/v1`), OpenAPI 3.1 / Swagger UI (`/docs`), อัปโหลดรูปภาพ (`/uploads`), auto-migrate และ seed ข้อมูลตัวอย่าง |
| **ฐานข้อมูล** | PostgreSQL 17 (Docker Compose) | เก็บข้อมูลผู้ใช้ (`users`), รีเฟรชโทเคน, ประกาศอสังหาฯ, รูปภาพ, รายการโปรด, ข้อความสอบถาม และข้อมูล 77 จังหวัด |
| **Authentication** | Native Email/Password (`Argon2id` + `JWT`) | สมัครสมาชิกและเก็บข้อมูลผู้ใช้ใน PostgreSQL โดยตรง หมุนเวียน refresh token ผ่าน BFF HttpOnly cookie (ไม่มี Facebook/Google/Firebase OAuth) |
| **Web GUI (`Frontend/`)** | Next.js 16.5.3 App Router (SSR), React 19, TypeScript, Vanilla CSS | เรนเดอร์ฝั่ง Server เพื่อ SEO ที่ดี รองรับ Light/Dark mode, 3 ภาษา (`TH`/`EN`/`ZH`), 3 สกุลเงิน (`THB`/`USD`/`CNY`) และ proxy `/uploads/*` แบบ same-origin |
| **Mobile App** | Flutter 3.50 / Dart 3 (`BF-property-Mobile`) | เชื่อมต่อ Rust API เดียวกัน ฟีเจอร์เทียบเท่าฝั่งเว็บ ดู branch `feat/flutter-v2-full-features` |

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
- **Health / Readiness**: `http://localhost:8080/health/ready`
- **Mailpit UI (กรณีใช้ Docker Compose)**: `http://localhost:8025`
- **บัญชีทดลอง**: อีเมล `demo@bf-property.com` / รหัสผ่าน `Password123!`

> **หมายเหตุตัวแปรแวดล้อมหลัก**: ตรวจสอบไฟล์ `.env.example` ในรากโปรเจกต์เพื่อกำหนดค่า `DATABASE_URL`, `JWT_SECRET`, `CORS_ORIGINS`, `SEED_DEMO_DATA`, `API_INTERNAL_URL` และ `NEXT_PUBLIC_API_URL`

---

## 3. ระบบสมาชิกและยืนยันตัวตน (ไม่มี Facebook Login)

BF-property v2 ย้ายระบบบัญชีผู้ใช้ทั้งหมดมาไว้ในฐานข้อมูล **PostgreSQL** (`users` table):

1. **สมัครสมาชิก (`/auth/signup`)**: กรอก **ชื่อ-นามสกุล**, **อีเมล**, **รหัสผ่าน** และ **ยืนยันรหัสผ่าน** (ระบบแฮชรหัสผ่านด้วย **Argon2id** และบันทึกใน PostgreSQL)
2. **เข้าสู่ระบบ (`/auth/signin`)**: ใช้อีเมลและรหัสผ่านในระบบเท่านั้น — **ไม่มีปุ่ม Facebook หรือ Google Login**
3. **การจัดการ Session**: Next.js BFF (`/api/auth/*`) จัดเก็บ access/refresh token ไว้ใน **HttpOnly Cookie** และหมุนเวียน refresh token อัตโนมัติเมื่อ token หมดอายุ
4. **ลืม/รีเซ็ต/เปลี่ยนรหัสผ่าน**: รองรับผ่าน `/auth/forgot-password`, `/auth/reset-password` และ `/profile/change-password`

![หน้าสมัครสมาชิกใหม่ BF-property Web](screenshots/web_signup.png)

*(หมายเหตุ: หน้า `/auth/signin` ผ่านการตรวจสอบแล้วว่ามีเฉพาะฟอร์ม Email/Password ภายในระบบและไม่มีปุ่ม Facebook/Google โดยระบบซ่อนภาพหน้าล็อกอินอัตโนมัติตามนโยบายความปลอดภัย)*

---

## 4. คู่มือการใช้งานหน้าจอหลัก (พร้อมภาพประกอบ)

### 4.1 หน้าแรก (`/`)

หน้าแรกแสดงแถบนำทางด้านบนพร้อมตัวสลับ **ภาษา (`TH`/`EN`/`ZH`)**, **สกุลเงิน (`THB`/`USD`/`CNY`)**, **ธีมสว่าง/มืด**, ปุ่ม **เข้าสู่ระบบ / สมัครสมาชิก**, กล่องค้นหาด่วน (ประเภท, จังหวัด, ช่วงราคา, ห้องนอนขั้นต่ำ) และรายการ **บ้านแนะนำสำหรับคุณ** ที่ดึงข้อมูลสดจาก PostgreSQL ผ่าน SSR

![หน้าแรก BF-property Web](screenshots/web_home.png)

### 4.2 หน้าค้นหาและตัวกรองขั้นสูง (`/properties`)

ผู้ใช้สามารถกรองประกาศได้อย่างละเอียด:
- คำค้นหา (ชื่อประกาศ, โครงการ, ทำเล)
- ประเภทอสังหาฯ (`บ้านเดี่ยว`, `ทาวน์เฮาส์`, `คอนโด`)
- จังหวัด (ครบทั้ง **77 จังหวัด**)
- ช่วงราคา (ต่ำสุด–สูงสุด) และช่วงขนาดพื้นที่
- ขนาดครอบครัว, จำนวนห้องนอน, ห้องน้ำ, ที่จอดรถขั้นต่ำ
- ตัวเลือก **มีเฟอร์นิเจอร์พร้อมอยู่**
- การเรียงลำดับ (ล่าสุด, ราคา ฯลฯ) และปุ่ม **ล้างตัวกรอง**

![หน้าค้นหาและตัวกรอง](screenshots/web_search.png)

### 4.3 หน้ารายละเอียดประกาศ (`/properties/[slug]`)

แสดงข้อมูลประกาศครบถ้วน:
- แกลเลอรีภาพขนาดใหญ่ แยกแท็บ **รูปภาพภายนอก / รูปภาพภายใน** พร้อมภาพย่อด้านล่าง
- ป้ายสถานะ (`พร้อมขาย`), ประเภท, จำนวนผู้เข้าชม, ปุ่ม **เพิ่มในรายการโปรด** และ **แชร์ประกาศ**
- ราคาหลัก ราคาต่อตารางวา ที่ตั้ง และสเปกครบ (ห้องนอน, ห้องน้ำ, ที่จอดรถ, ขนาดพื้นที่, ชั้น, ขนาดครอบครัว, ปีที่สร้าง)
- กล่อง **ติดต่อเจ้าของประกาศ** ด้านขวาสำหรับส่งข้อความสอบถามโดยตรงไปยังเจ้าของประกาศ

![หน้ารายละเอียดประกาศ](screenshots/web_detail.png)

### 4.4 แผนที่ OpenStreetMap และเครื่องคำนวณสินเชื่อบ้าน

เมื่อเลื่อนลงในหน้ารายละเอียดประกาศจะพบ:
- **ที่ตั้งและแผนที่ (`Leaflet + OpenStreetMap`)**: แสดงหมุดตำแหน่งจริง จุดสังเกต และปุ่ม **เปิดใน Google Maps**
- **คำนวณสินเชื่อบ้าน**: ปรับราคาอสังหาฯ, เงินดาวน์ (`%`), อัตราดอกเบี้ยต่อปี (`%`) และระยะเวลาผ่อน (`ปี`) เพื่อดูยอดผ่อนต่อเดือน เงินดาวน์ วงเงินกู้ เงินต้นงวดแรก ดอกเบี้ยงวดแรก และดอกเบี้ยรวมตลอดสัญญาแบบเรียลไทม์

![แผนที่ OpenStreetMap และเครื่องคำนวณสินเชื่อบ้าน](screenshots/web_loan_contact.png)

### 4.5 ฟีเจอร์จัดการประกาศและบัญชีผู้ใช้ (หลังเข้าสู่ระบบ)

| เส้นทาง (Route) | ฟังก์ชันการทำงาน |
| :--- | :--- |
| **`/listings/new`** | วิซาร์ดลงประกาศ **3 ขั้นตอน**: ข้อมูลหลักและสเปก → สิ่งอำนวยความสะดวก/ตำแหน่งบนแผนที่/สถานที่ใกล้เคียง → อัปโหลดรูปภาพภายนอก–ภายใน (รองรับ JPEG/PNG/WebP สูงสุด 5 MB) |
| **`/listings/[id]/edit`** | แก้ไขข้อมูลประกาศและจัดการรูปภาพเดิม |
| **`/my-properties`** | ดูประกาศของฉันทั้งหมด ค้นหา กรองตามสถานะ เปลี่ยนสถานะประกาศ (พร้อมขาย/จองแล้ว/ขายแล้ว) เปิดดูข้อความสนใจ (`inquiries`) และลบประกาศ |
| **`/favorites`** | รายการประกาศโปรดที่บันทึกไว้ พร้อมปุ่มยกเลิกแบบทันที |
| **`/profile`** | ดูและแก้ไขข้อมูลส่วนตัว อัปโหลดรูปโปรไฟล์ (`avatar`) |
| **`/profile/change-password`** | เปลี่ยนรหัสผ่านเดิมเป็นรหัสผ่านใหม่ (ตรวจสอบรหัสเดิมก่อนบันทึก) |
| **`/terms`** | ข้อตกลงและเงื่อนไขการใช้งาน |

---

## 5. เอกสาร API และ Swagger UI (`/docs`)

ระบบให้บริการ **OpenAPI 3.1** ผ่าน `utoipa` โดยสามารถทดลองเรียกใช้งานทุก Endpoint และทดสอบ JWT Bearer Token ผ่านปุ่ม **Authorize** ได้ที่ `http://localhost:8080/docs`

![Swagger UI ของ BF-property REST API v2](screenshots/api_swagger.png)

### สรุปกลุ่ม Endpoint หลัก (`/api/v1`)

| กลุ่ม | Endpoint ตัวอย่าง | คำอธิบาย |
| :--- | :--- | :--- |
| **Auth** | `POST /auth/register`, `/login`, `/refresh`, `/logout`, `/forgot-password`, `/reset-password`, `PUT /auth/change-password` | จัดการสมาชิกและโทเคนใน PostgreSQL |
| **Users** | `GET/PUT /users/me`, `POST /users/me/avatar` | ข้อมูลโปรไฟล์และรูปประจำตัว |
| **Properties** | `GET/POST /properties`, `GET /properties/recommended`, `GET /properties/mine`, `GET /properties/{id_or_slug}`, `PUT/DELETE /properties/{id}`, `PATCH /properties/{id}/status` | ค้นหา สร้าง แก้ไข เปลี่ยนสถานะ และลบประกาศ |
| **Uploads** | `POST /uploads/images` | อัปโหลดภาพ (ตรวจ magic bytes JPEG/PNG/WebP, สูงสุด 5 MB) |
| **Favorites** | `GET /favorites`, `POST/DELETE /favorites/{property_id}` | บันทึก/ลบรายการโปรด |
| **Inquiries** | `GET/POST /properties/{id}/inquiries` | ส่งและอ่านข้อความติดต่อเจ้าของประกาศ |
| **Reference** | `GET /reference/provinces`, `GET /reference/options` | รายชื่อ 77 จังหวัดและตัวเลือกตัวกรอง |
| **Subscriptions** | `POST /subscriptions` | สมัครรับข่าวสาร |
| **System** | `GET /system/status`, `/health`, `/health/ready` | ตรวจสอบความพร้อมของ API และฐานข้อมูล |

---

## 6. การรันชุดทดสอบอัตโนมัติ

```bash
# Rust API: Unit + PostgreSQL integration tests และ Clippy
cd Backend && cargo test && cargo clippy --all-targets -- -D warnings

# Next.js SSR Web: Typecheck, Vitest และ Production Build
cd Frontend && npm run typecheck && npm test && npm run build
```

ผลตรวจสอบล่าสุด:
- **Backend (`cargo test`)**: 18/18 ผ่าน (16 unit + 2 Postgres integration), `clippy -D warnings` 0 errors / 0 warnings
- **Frontend (`vitest`)**: 5/5 ไฟล์ (19/19 tests) ผ่าน, `tsc --noEmit` 0 errors
