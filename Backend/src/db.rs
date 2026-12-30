use crate::utils::password::hash_password;
use serde_json::json;
use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;
use std::path::Path;
use uuid::Uuid;

pub async fn create_pool(database_url: &str) -> Result<PgPool, sqlx::Error> {
    PgPoolOptions::new()
        .max_connections(15)
        .connect(database_url)
        .await
}

pub async fn run_migrations(pool: &PgPool) -> Result<(), sqlx::migrate::MigrateError> {
    sqlx::migrate!("./migrations").run(pool).await
}

async fn copy_seed_assets(seed_assets_dir: &Path, upload_dir: &Path) {
    let target = upload_dir.join("seed");
    if tokio::fs::create_dir_all(&target).await.is_err() {
        return;
    }
    let Ok(mut entries) = tokio::fs::read_dir(seed_assets_dir).await else {
        tracing::warn!(dir = %seed_assets_dir.display(), "Seed assets directory not found");
        return;
    };
    while let Ok(Some(entry)) = entries.next_entry().await {
        let src = entry.path();
        if src.is_file() {
            let dst = target.join(entry.file_name());
            let _ = tokio::fs::copy(&src, &dst).await;
        }
    }
}

struct SeedProp<'a> {
    slug: &'a str,
    name: &'a str,
    project_name: Option<&'a str>,
    building: Option<&'a str>,
    property_type: i16,
    listing_intent: &'a str,
    status: i16,
    price: i64,
    rent_deposit: Option<i64>,
    min_lease_months: Option<i32>,
    is_verified: bool,
    size: f64,
    family_size: i16,
    beds: i32,
    baths: i32,
    floors: i32,
    parking: i32,
    year_built: i32,
    lat: f64,
    lng: f64,
    address: &'a str,
    landmark: &'a str,
    sub_district: &'a str,
    district: &'a str,
    province: &'a str,
    zip: &'a str,
    img: &'a str,
    views: i64,
    detail: &'a str,
}

async fn insert_seed_property(pool: &PgPool, demo_user_id: Uuid, demo_email: &str, p: &SeedProp<'_>) {
    let images = json!([
        { "original": p.img, "thumbnail": p.img },
        { "original": "/uploads/seed/house-1.jpg", "thumbnail": "/uploads/seed/house-1.jpg" }
    ]);
    let furniture = json!(["เครื่องปรับอากาศ", "เครื่องทำน้ำอุ่น", "ตู้เย็น", "โซฟา", "เตียง"]);
    let central = json!(["เจ้าหน้าที่รักษาความปลอดภัย", "สระว่ายน้ำ", "ฟิตเนส"]);
    let nearby = json!([
        { "name": p.landmark, "distance_meters": 650 },
        { "name": "โรงพยาบาลใกล้เคียง", "distance_meters": 2100 }
    ]);

    let _ = sqlx::query(
        r#"
        INSERT INTO properties (
            owner_id, slug, name, project_name, building, property_type, listing_intent,
            status, price, rent_deposit, min_lease_months, is_verified,
            property_size, family_size, bedrooms, bathrooms, floors, parking_spaces,
            year_built, detail, latitude, longitude, address, landmark, sub_district,
            district, province, zip_code, furniture, central_services, nearby_places,
            first_image, outside_images, inside_images, contact_email, view_count
        ) VALUES (
            $1, $2, $3, $4, $5, $6, $7,
            $8, $9, $10, $11, $12,
            $13, $14, $15, $16, $17, $18,
            $19, $20, $21, $22, $23, $24, $25,
            $26, $27, $28, $29, $30, $31,
            $32, $33, $34, $35, $36
        )
        ON CONFLICT (slug) DO NOTHING
        "#,
    )
    .bind(demo_user_id)
    .bind(p.slug)
    .bind(p.name)
    .bind(p.project_name)
    .bind(p.building)
    .bind(p.property_type)
    .bind(p.listing_intent)
    .bind(p.status)
    .bind(p.price)
    .bind(p.rent_deposit)
    .bind(p.min_lease_months)
    .bind(p.is_verified)
    .bind(p.size)
    .bind(p.family_size)
    .bind(p.beds)
    .bind(p.baths)
    .bind(p.floors)
    .bind(p.parking)
    .bind(p.year_built)
    .bind(p.detail)
    .bind(p.lat)
    .bind(p.lng)
    .bind(p.address)
    .bind(p.landmark)
    .bind(p.sub_district)
    .bind(p.district)
    .bind(p.province)
    .bind(p.zip)
    .bind(furniture)
    .bind(central)
    .bind(nearby)
    .bind(p.img)
    .bind(images.clone())
    .bind(images)
    .bind(demo_email)
    .bind(p.views)
    .execute(pool)
    .await;
}

pub async fn seed_demo_data(pool: &PgPool, seed_assets_dir: &Path, upload_dir: &Path) {
    copy_seed_assets(seed_assets_dir, upload_dir).await;

    // Always ensure admin account exists (idempotent)
    let admin_email = "admin@bf-property.com";
    if let Ok(admin_hash) = hash_password("Admin123!") {
        let _ = sqlx::query(
            r#"
            INSERT INTO users (email, password_hash, display_name, phone, role, email_verified_at)
            VALUES ($1, $2, $3, $4, 'admin', NOW())
            ON CONFLICT (email) DO NOTHING
            "#,
        )
        .bind(admin_email)
        .bind(admin_hash)
        .bind("BF System Admin")
        .bind("02-000-1234")
        .execute(pool)
        .await;
    }

    let demo_email = "demo@bf-property.com";
    let demo_user_id: Uuid = match sqlx::query_as::<_, (Uuid,)>(
        "SELECT id FROM users WHERE email = $1",
    )
    .bind(demo_email)
    .fetch_optional(pool)
    .await
    {
        Ok(Some((id,))) => {
            let _ = sqlx::query(
                "UPDATE users SET email_verified_at = COALESCE(email_verified_at, NOW()) WHERE id = $1",
            )
            .bind(id)
            .execute(pool)
            .await;
            id
        }
        _ => {
            let hash = match hash_password("Password123!") {
                Ok(h) => h,
                Err(_) => return,
            };
            match sqlx::query_as::<_, (Uuid,)>(
                r#"
                INSERT INTO users (email, password_hash, display_name, phone, gender, email_verified_at)
                VALUES ($1, $2, $3, $4, 2, NOW())
                RETURNING id
                "#,
            )
            .bind(demo_email)
            .bind(hash)
            .bind("BF Demo Owner")
            .bind("081-234-5678")
            .fetch_one(pool)
            .await
            {
                Ok((id,)) => id,
                Err(e) => {
                    tracing::warn!(error = %e, "Failed to insert demo user");
                    return;
                }
            }
        }
    };

    // Flagship verified backfill for existing seeded DBs
    let _ = sqlx::query(
        r#"
        UPDATE properties SET is_verified = TRUE
        WHERE slug IN (
            'grand-residence-sukhumvit',
            'nimman-horizon-condo',
            'urban-park-townhome-rama9',
            'breeze-villa-pattaya-beach'
        ) AND is_verified = FALSE
        "#,
    )
    .execute(pool)
    .await;

    let rental_items = vec![
        SeedProp {
            slug: "thonglor-sky-loft-for-rent",
            name: "Thonglor Sky Loft Residence (For Rent)",
            project_name: Some("Thonglor Sky Loft"),
            building: Some("Tower S"),
            property_type: 3,
            listing_intent: "rent",
            status: 1,
            price: 38_000,
            rent_deposit: Some(76_000),
            min_lease_months: Some(12),
            is_verified: true,
            size: 62.0,
            family_size: 1,
            beds: 2,
            baths: 2,
            floors: 19,
            parking: 1,
            year_built: 2024,
            lat: 13.7367,
            lng: 100.5831,
            address: "120 ซอยสุขุมวิท 55 (ทองหล่อ)",
            landmark: "ใกล้ BTS ทองหล่อ 400 ม.",
            sub_district: "คลองตันเหนือ",
            district: "วัฒนา",
            province: "กรุงเทพมหานคร",
            zip: "10110",
            img: "/uploads/seed/condo.jpg",
            views: 192,
            detail: "คอนโดให้เช่าตกแต่งสไตล์ลอฟท์โมเดิร์น เฟอร์นิเจอร์ครบ พร้อมเข้าอยู่ ใจกลางทองหล่อ ใกล้รถไฟฟ้าและคอมมูนิตี้มอลล์",
        },
        SeedProp {
            slug: "chiang-mai-riverside-villa-rent",
            name: "Chiang Mai Riverside Villa (For Rent)",
            project_name: None,
            building: None,
            property_type: 1,
            listing_intent: "rent",
            status: 1,
            price: 28_000,
            rent_deposit: Some(56_000),
            min_lease_months: Some(6),
            is_verified: true,
            size: 155.0,
            family_size: 2,
            beds: 3,
            baths: 2,
            floors: 2,
            parking: 2,
            year_built: 2022,
            lat: 18.7883,
            lng: 99.0040,
            address: "78 ถนนเจริญราษฎร์",
            landmark: "ใกล้แม่น้ำปิงและตลาดวโรรส",
            sub_district: "วัดเกต",
            district: "เมืองเชียงใหม่",
            province: "เชียงใหม่",
            zip: "50000",
            img: "/uploads/seed/chiangmai.jpg",
            views: 164,
            detail: "บ้านเดี่ยวให้เช่าบรรยากาศร่มรื่นริมแม่น้ำปิง เหมาะสำหรับอยู่อาศัยระยะยาวหรือ Work From Home พร้อมสวนส่วนตัว",
        },
    ];

    for p in &rental_items {
        insert_seed_property(pool, demo_user_id, demo_email, p).await;
    }

    let existing_sale: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM properties WHERE listing_intent = 'sale'",
    )
    .fetch_one(pool)
    .await
    .unwrap_or(0);
    if existing_sale > 0 {
        return;
    }

    let items = vec![
        SeedProp {
            slug: "grand-residence-sukhumvit",
            name: "Grand Residence Sukhumvit",
            project_name: None,
            building: None,
            property_type: 1,
            listing_intent: "sale",
            status: 1,
            price: 12_500_000,
            rent_deposit: None,
            min_lease_months: None,
            is_verified: true,
            size: 185.0,
            family_size: 2,
            beds: 4,
            baths: 4,
            floors: 2,
            parking: 3,
            year_built: 2023,
            lat: 13.7307,
            lng: 100.5698,
            address: "88/12 ซอยสุขุมวิท 39",
            landmark: "ใกล้ BTS พร้อมพงษ์",
            sub_district: "คลองตันเหนือ",
            district: "วัฒนา",
            province: "กรุงเทพมหานคร",
            zip: "10110",
            img: "/uploads/seed/singlehouse.jpg",
            views: 342,
            detail: "บ้านเดี่ยวหรูสไตล์โมเดิร์น ใจกลางสุขุมวิท พื้นที่ใช้สอยกว้างขวาง พร้อมสวนส่วนตัวและระบบรักษาความปลอดภัย 24 ชั่วโมง",
        },
        SeedProp {
            slug: "nimman-horizon-condo",
            name: "Nimman Horizon Condo",
            project_name: Some("Nimman Horizon"),
            building: Some("Tower A"),
            property_type: 3,
            listing_intent: "sale",
            status: 1,
            price: 3_450_000,
            rent_deposit: None,
            min_lease_months: None,
            is_verified: true,
            size: 52.0,
            family_size: 1,
            beds: 2,
            baths: 1,
            floors: 8,
            parking: 1,
            year_built: 2022,
            lat: 18.7961,
            lng: 98.9675,
            address: "15 ถนนนิมมานเหมินท์",
            landmark: "ใกล้ห้างเมญ่า",
            sub_district: "สุเทพ",
            district: "เมืองเชียงใหม่",
            province: "เชียงใหม่",
            zip: "50200",
            img: "/uploads/seed/condo.jpg",
            views: 289,
            detail: "คอนโดมิเนียมแต่งครบ วิวดอยสุเทพ ทำเลนิมมาน เดินทางสะดวก ใกล้ร้านอาหารและคาเฟ่ชื่อดัง",
        },
        SeedProp {
            slug: "urban-park-townhome-rama9",
            name: "Urban Park Townhome Rama 9",
            project_name: None,
            building: None,
            property_type: 2,
            listing_intent: "sale",
            status: 1,
            price: 4_290_000,
            rent_deposit: None,
            min_lease_months: None,
            is_verified: true,
            size: 120.0,
            family_size: 1,
            beds: 3,
            baths: 3,
            floors: 3,
            parking: 2,
            year_built: 2021,
            lat: 13.7544,
            lng: 100.5947,
            address: "210/7 ถนนพระราม 9",
            landmark: "ใกล้เซ็นทรัลพระราม 9",
            sub_district: "ห้วยขวาง",
            district: "ห้วยขวาง",
            province: "กรุงเทพมหานคร",
            zip: "10310",
            img: "/uploads/seed/townhouse.jpg",
            views: 215,
            detail: "ทาวน์โฮม 3 ชั้น ตกแต่งพร้อมอยู่ เหมาะสำหรับอยู่อาศัยและโฮมออฟฟิศ ใกล้ทางด่วนและรถไฟฟ้า",
        },
        SeedProp {
            slug: "breeze-villa-pattaya-beach",
            name: "Breeze Villa Pattaya",
            project_name: None,
            building: None,
            property_type: 1,
            listing_intent: "sale",
            status: 2,
            price: 8_900_000,
            rent_deposit: None,
            min_lease_months: None,
            is_verified: true,
            size: 210.0,
            family_size: 3,
            beds: 4,
            baths: 3,
            floors: 2,
            parking: 2,
            year_built: 2020,
            lat: 12.9236,
            lng: 100.8825,
            address: "55/9 ถนนเลียบชายหาดจอมเทียน",
            landmark: "ใกล้หาดจอมเทียน 500 ม.",
            sub_district: "หนองปรือ",
            district: "บางละมุง",
            province: "ชลบุรี",
            zip: "20150",
            img: "/uploads/seed/chonburi.jpg",
            views: 198,
            detail: "บ้านพักตากอากาศใกล้ทะเล สระว่ายน้ำส่วนตัว บรรยากาศเงียบสงบ เหมาะสำหรับครอบครัวใหญ่และการลงทุนปล่อยเช่า",
        },
        SeedProp {
            slug: "rayong-bay-garden-home",
            name: "Rayong Bay Garden Home",
            project_name: None,
            building: None,
            property_type: 1,
            listing_intent: "sale",
            status: 1,
            price: 3_150_000,
            rent_deposit: None,
            min_lease_months: None,
            is_verified: false,
            size: 145.0,
            family_size: 2,
            beds: 3,
            baths: 2,
            floors: 1,
            parking: 2,
            year_built: 2019,
            lat: 12.6814,
            lng: 101.2816,
            address: "102/4 ถนนสุขุมวิท",
            landmark: "ใกล้แหลมทองระยอง",
            sub_district: "ท่าประดู่",
            district: "เมืองระยอง",
            province: "ระยอง",
            zip: "21000",
            img: "/uploads/seed/rayong.jpg",
            views: 144,
            detail: "บ้านเดี่ยวชั้นเดียว พื้นที่สวนรอบบ้านกว้างขวาง ใกล้ชายทะเลและนิคมอุตสาหกรรม เดินทางสะดวก",
        },
        SeedProp {
            slug: "mae-fah-luang-hill-residence",
            name: "Mae Fah Luang Hill Residence",
            project_name: None,
            building: None,
            property_type: 2,
            listing_intent: "sale",
            status: 1,
            price: 2_390_000,
            rent_deposit: None,
            min_lease_months: None,
            is_verified: false,
            size: 98.0,
            family_size: 1,
            beds: 3,
            baths: 2,
            floors: 2,
            parking: 2,
            year_built: 2024,
            lat: 20.0449,
            lng: 99.8943,
            address: "333/18 ถนนพหลโยธิน",
            landmark: "ใกล้มหาวิทยาลัยแม่ฟ้าหลวง",
            sub_district: "ท่าสุด",
            district: "เมืองเชียงราย",
            province: "เชียงราย",
            zip: "57100",
            img: "/uploads/seed/house-2.jpg",
            views: 267,
            detail: "ทาวน์เฮาส์สร้างใหม่ อากาศดี วิวภูเขา ใกล้มหาวิทยาลัยแม่ฟ้าหลวงและสนามบินเชียงราย",
        },
        SeedProp {
            slug: "skyline-riverfront-condo-bangkok",
            name: "Skyline Riverfront Condo",
            project_name: Some("Skyline Riverfront"),
            building: Some("Building B"),
            property_type: 3,
            listing_intent: "sale",
            status: 1,
            price: 6_800_000,
            rent_deposit: None,
            min_lease_months: None,
            is_verified: false,
            size: 68.0,
            family_size: 1,
            beds: 2,
            baths: 2,
            floors: 28,
            parking: 1,
            year_built: 2023,
            lat: 13.7192,
            lng: 100.5112,
            address: "99 ถนนเจริญนคร",
            landmark: "ใกล้ ICONSIAM",
            sub_district: "คลองต้นไทร",
            district: "คลองสาน",
            province: "กรุงเทพมหานคร",
            zip: "10600",
            img: "/uploads/seed/bangkok.jpg",
            views: 310,
            detail: "คอนโดวิวแม่น้ำเจ้าพระยาชั้นสูง ส่วนกลางครบทั้งสระว่ายน้ำ ฟิตเนส และเลานจ์ลอยฟ้า",
        },
        SeedProp {
            slug: "doi-suthep-view-villa",
            name: "Doi Suthep View Villa",
            project_name: None,
            building: None,
            property_type: 1,
            listing_intent: "sale",
            status: 1,
            price: 5_900_000,
            rent_deposit: None,
            min_lease_months: None,
            is_verified: false,
            size: 160.0,
            family_size: 2,
            beds: 3,
            baths: 3,
            floors: 2,
            parking: 2,
            year_built: 2021,
            lat: 18.7883,
            lng: 98.9853,
            address: "42/5 ถนนคันคลองชลประทาน",
            landmark: "ใกล้สนามกีฬา 700 ปี",
            sub_district: "ช้างเผือก",
            district: "เมืองเชียงใหม่",
            province: "เชียงใหม่",
            zip: "50300",
            img: "/uploads/seed/chiangmai.jpg",
            views: 175,
            detail: "บ้านเดี่ยวสไตล์ล้านนาโมเดิร์น วิวเขาสวยเงียบสงบ พร้อมเฟอร์นิเจอร์บิวท์อินครบชุด",
        },
    ];

    for p in &items {
        insert_seed_property(pool, demo_user_id, demo_email, p).await;
    }

    tracing::info!("Seeded BF-property demo user, admin user, and 10 properties");
}
