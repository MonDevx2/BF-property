# เปิด BF-property บนเซิร์ฟเวอร์จริง

ทั้งระบบรันบนเซิร์ฟเวอร์เครื่องเดียวด้วย Docker มี HTTPS อยู่ด้านหน้า และสำรองฐานข้อมูลกับรูปทุกคืน

## สิ่งที่ต้องมี

- เซิร์ฟเวอร์ Linux ที่มี Docker และ Docker Compose v2.24 ขึ้นไป แรมอย่างน้อย 4 GB เพราะต้อง build API บนเครื่อง
- โดเมนที่ชี้มาที่ IP ของเซิร์ฟเวอร์ (DNS แบบ A record)
- เปิด port 80 และ 443 เท่านั้น ฐานข้อมูลและ API ไม่ได้เปิดออกอินเทอร์เน็ต
- บัญชีของผู้ให้บริการส่งอีเมลแบบ SMTP ใช้ส่งลิงก์ตั้งรหัสผ่านใหม่ แจ้งเตือน และจดหมายข่าว

## เปิดครั้งแรก

1. ดาวน์โหลดโค้ดมาไว้บนเซิร์ฟเวอร์

   ```bash
   git clone https://github.com/MonDevx2/BF-property.git
   cd BF-property
   ```

2. สร้างไฟล์ตั้งค่า คำสั่งนี้สุ่มค่าลับให้ใหม่ทั้งหมด

   ```bash
   scripts/server.sh init your-domain.com
   ```

3. เปิดไฟล์ `.env.production` แล้วเติมค่า `SMTP_HOST` `SMTP_USER` `SMTP_PASS` `SMTP_FROM` และ `SUPPORT_EMAIL` (อีเมลที่แสดงท้ายเว็บ)

4. เปิดระบบ ครั้งแรกจะใช้เวลา build ถ้าค่าที่จำเป็นยังไม่ครบ คำสั่งจะหยุดและบอกชื่อค่านั้น

   ```bash
   scripts/server.sh up
   ```

5. สมัครบัญชีของคุณบนเว็บ แล้วให้สิทธิ์แอดมินกับบัญชีนั้น ระบบจริงไม่มีบัญชีตัวอย่างให้

   ```bash
   scripts/server.sh admin you@example.com
   ```

ใบรับรอง HTTPS ออกและต่ออายุเองโดย Caddy

## อัปเดตเวอร์ชัน

```bash
scripts/server.sh backup
git pull
scripts/server.sh up
```

ฐานข้อมูลปรับโครงสร้างเองตอน API เปิด

## สำรองและกู้คืน

ทุกคืนตอนตี 3 (เปลี่ยนได้ที่ `BACKUP_HOUR`) ระบบจะเก็บ 2 ไฟล์ไว้ในโฟลเดอร์ `BACKUP_DIR` และลบไฟล์ที่เก่ากว่า `BACKUP_KEEP_DAYS` วัน

| ไฟล์ | เก็บอะไร |
| :--- | :--- |
| `db-20270131-030000.dump` | ฐานข้อมูลทั้งหมด |
| `uploads-20270131-030000.tar.gz` | รูปทั้งหมด |

```bash
scripts/server.sh backup                    # สำรองเดี๋ยวนี้
scripts/server.sh restore 20270131-030000   # กู้คืนจากเวลาที่ระบุ
```

คำสั่งกู้คืนจะสำรองข้อมูลปัจจุบันไว้ก่อน แล้วค่อยแทนที่ ระหว่างนั้นเว็บจะปิดชั่วคราว ควรลองกู้คืนบนเครื่องอื่นสักครั้งก่อนมีผู้ใช้จริง

### ส่งไฟล์สำรองไปเก็บนอกเครื่อง

ไฟล์สำรองที่อยู่บนเครื่องเดียวกันจะหายไปพร้อมเครื่อง ให้ส่งไปเก็บที่อื่นด้วย

1. สร้างไฟล์ `deploy/rclone.conf` ด้วย `rclone config` รองรับ S3, Google Drive, Backblaze และอื่น ๆ
2. ใส่ปลายทางใน `.env.production` เช่น `BACKUP_REMOTE=mybucket:bf-property`
3. รัน `scripts/server.sh up` อีกครั้ง จากนั้นระบบจะส่งไฟล์ใหม่ทุกชั่วโมง

ไฟล์สำรองมีข้อมูลส่วนตัวของผู้ใช้ ปลายทางต้องไม่เปิดให้คนอื่นอ่าน

## ก่อนเปิดให้คนทั่วไปใช้

อ่านหน้า `/privacy` และแก้ให้ตรงกับธุรกิจของคุณ ข้อความอยู่ที่ `Frontend/src/lib/privacy-text.ts` ถ้าจะลง Google Play ให้ใส่ `https://your-domain.com/privacy` เป็นนโยบายความเป็นส่วนตัว และ `https://your-domain.com/account/delete` เป็นหน้าขอลบบัญชี

## แอปมือถือ

ตั้งค่าใน repo ของ [BF-property-Mobile](https://github.com/MonDevx2/BF-property-Mobile) ที่ Settings > Secrets and variables > Actions > Variables

| ตัวแปร | ค่า |
| :--- | :--- |
| `API_BASE_URL` | `https://your-domain.com` |
| `WEB_BASE_URL` | `https://your-domain.com` |

## แจ้งเตือนถึงเครื่องและจดหมายข่าว

- **บนเว็บ:** ใช้ได้เลยเมื่อเว็บเป็น HTTPS ผู้ใช้เปิดเองที่หน้าการแจ้งเตือน API สร้างกุญแจให้ตอนเปิดครั้งแรกและเก็บไว้ในฐานข้อมูล บน iPhone ต้องเพิ่มเว็บไปที่หน้าจอโฮมก่อน
- **ในแอปมือถือ:** ต้องมีโปรเจกต์ Firebase ดาวน์โหลดกุญแจ service account มาไว้ที่ `deploy/keys/firebase.json` แล้วตั้ง `FCM_SERVICE_ACCOUNT_FILE=/keys/firebase.json` ส่วนฝั่งแอปดูใน README ของ BF-property-Mobile
- **จดหมายข่าว:** ส่งสัปดาห์ละครั้งตอน 9 โมงเช้าของวันที่ตั้งใน `NEWSLETTER_WEEKDAY` เฉพาะคนที่กดยืนยันในอีเมลแล้ว และเฉพาะสัปดาห์ที่มีประกาศใหม่ ถ้าไม่ต้องการส่ง ให้เว้นค่านี้ว่างไว้

## เก็บเงินค่าดันประกาศ

ตั้ง `BOOST_PROMPTPAY_ID` และ `BOOST_PRICE` ใน `.env.production` แล้วรัน `scripts/server.sh up` ผู้ลงประกาศจะเห็นราคา สแกนจ่าย และส่งสลิป แอดมินตรวจที่ `/admin` แท็บ **ค่าดันประกาศ** โดยเทียบกับบัญชีรับเงินก่อนอนุมัติ ระบบไม่ได้เช็กกับธนาคารให้ ปุ่มจ่ายเงินมีเฉพาะบนเว็บ เพราะ App Store และ Google Play มีกฎเรื่องการขายบริการดิจิทัลในแอป

## ต่อกับ BFhotel ผ่าน gateway

BF-property อยู่ในเครือข่าย Docker ชื่อ `bf-property_default` เหมือนตอนรันแบบปกติ [BF-API-GATEWAY](https://github.com/MonDevx2/BF-API-GATEWAY) จึงต่อได้โดยไม่ต้องแก้อะไร ใส่ `BFHOTEL_API_URL` และ `BFHOTEL_API_KEY` ใน `.env.production` แล้วรัน `scripts/server.sh up`

## ให้ทีมงานเข้าหลังบ้านด้วยบัญชี BF-HRM

ตั้ง 3 ค่าใน `.env.production` แล้วรัน `scripts/server.sh up`

| ค่า | ใส่อะไร |
| :--- | :--- |
| `HRM_API_URL` | ที่อยู่ gateway ที่ลงท้ายด้วย `/hrm` เช่น `http://bf-gateway:8090/hrm` |
| `HRM_SERVICE_KEY` | ค่าเดียวกับ `BFPROPERTY_SERVICE_KEY` ของ BF-HRM |
| `HRM_WEB_URL` | ที่อยู่เว็บ BF-HRM ที่พนักงานเปิด |

หน้าเข้าสู่ระบบจะมีลิงก์สำหรับทีมงาน บทบาทและการปิดบัญชีทำที่ BF-HRM มีผลที่นี่ภายในราว 30 วินาที บัญชีทีมงานเดิมให้แอดมินกด **ผูกกับ BF-HRM** ที่แท็บผู้ใช้งาน ควรเหลือแอดมินที่มีรหัสผ่านของตัวเองไว้ 1 บัญชี เผื่อ BF-HRM ใช้งานไม่ได้

## เมื่อมีปัญหา

```bash
scripts/server.sh ps      # บริการไหนเปิดอยู่
scripts/server.sh logs    # ข้อความจากทุกบริการ
```

- **ขึ้นว่าใบรับรองไม่ถูกต้อง:** โดเมนยังไม่ชี้มาที่เครื่องนี้ หรือ port 80 ถูกปิด
- **อีเมลไม่ถึง:** ดู `scripts/server.sh logs api` ถ้าส่งไม่ออก สาเหตุจะอยู่ในนั้น
