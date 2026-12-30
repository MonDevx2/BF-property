use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use utoipa::ToSchema;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct LabeledOption {
    pub value: i16,
    pub code: String,
    pub label_th: String,
    pub label_en: String,
    pub label_zh: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ReferenceOptions {
    pub property_types: Vec<LabeledOption>,
    pub statuses: Vec<LabeledOption>,
    pub family_sizes: Vec<LabeledOption>,
    pub furniture: Vec<String>,
    pub central_services: Vec<String>,
    pub currency_rates: HashMap<String, f64>,
}

/// All 77 provinces of Thailand (including บึงกาฬ / Bueng Kan).
pub const THAI_PROVINCES: &[&str] = &[
    "กรุงเทพมหานคร",
    "กระบี่",
    "กาญจนบุรี",
    "กาฬสินธุ์",
    "กำแพงเพชร",
    "ขอนแก่น",
    "จันทบุรี",
    "ฉะเชิงเทรา",
    "ชลบุรี",
    "ชัยนาท",
    "ชัยภูมิ",
    "ชุมพร",
    "เชียงราย",
    "เชียงใหม่",
    "ตรัง",
    "ตราด",
    "ตาก",
    "นครนายก",
    "นครปฐม",
    "นครพนม",
    "นครราชสีมา",
    "นครศรีธรรมราช",
    "นครสวรรค์",
    "นนทบุรี",
    "นราธิวาส",
    "น่าน",
    "บึงกาฬ",
    "บุรีรัมย์",
    "ปทุมธานี",
    "ประจวบคีรีขันธ์",
    "ปราจีนบุรี",
    "ปัตตานี",
    "พระนครศรีอยุธยา",
    "พะเยา",
    "พังงา",
    "พัทลุง",
    "พิจิตร",
    "พิษณุโลก",
    "เพชรบุรี",
    "เพชรบูรณ์",
    "แพร่",
    "ภูเก็ต",
    "มหาสารคาม",
    "มุกดาหาร",
    "แม่ฮ่องสอน",
    "ยโสธร",
    "ยะลา",
    "ร้อยเอ็ด",
    "ระนอง",
    "ระยอง",
    "ราชบุรี",
    "ลพบุรี",
    "ลำปาง",
    "ลำพูน",
    "เลย",
    "ศรีสะเกษ",
    "สกลนคร",
    "สงขลา",
    "สตูล",
    "สมุทรปราการ",
    "สมุทรสงคราม",
    "สมุทรสาคร",
    "สระแก้ว",
    "สระบุรี",
    "สิงห์บุรี",
    "สุโขทัย",
    "สุพรรณบุรี",
    "สุราษฎร์ธานี",
    "สุรินทร์",
    "หนองคาย",
    "หนองบัวลำภู",
    "อ่างทอง",
    "อำนาจเจริญ",
    "อุดรธานี",
    "อุตรดิตถ์",
    "อุทัยธานี",
    "อุบลราชธานี",
];

pub const FURNITURE_ITEMS: &[&str] = &[
    "เครื่องปรับอากาศ",
    "พัดลม",
    "เครื่องฟอกอากาศ",
    "เครื่องทำน้ำอุ่น",
    "ตู้เย็น",
    "ตู้เสื้อผ้า",
    "ชุดโต๊ะเก้าอี้",
    "โซฟา",
    "เตียง",
];

pub const CENTRAL_SERVICES: &[&str] = &[
    "เจ้าหน้าที่รักษาความปลอดภัย",
    "สระว่ายน้ำ",
    "ฟิตเนส",
    "สนามเด็กเล่น",
    "รถรับส่ง",
];

pub fn build_reference_options() -> ReferenceOptions {
    let mut currency_rates = HashMap::new();
    currency_rates.insert("THB".to_string(), 1.0);
    currency_rates.insert("USD".to_string(), 0.029);
    currency_rates.insert("CNY".to_string(), 0.21);

    ReferenceOptions {
        property_types: vec![
            LabeledOption {
                value: 1,
                code: "single_house".to_string(),
                label_th: "บ้านเดี่ยว".to_string(),
                label_en: "Single House".to_string(),
                label_zh: "独栋别墅".to_string(),
            },
            LabeledOption {
                value: 2,
                code: "townhouse".to_string(),
                label_th: "ทาวน์เฮาส์".to_string(),
                label_en: "Townhouse".to_string(),
                label_zh: "联排别墅".to_string(),
            },
            LabeledOption {
                value: 3,
                code: "condo".to_string(),
                label_th: "คอนโด".to_string(),
                label_en: "Condominium".to_string(),
                label_zh: "公寓".to_string(),
            },
        ],
        statuses: vec![
            LabeledOption {
                value: 1,
                code: "ready".to_string(),
                label_th: "พร้อมขาย".to_string(),
                label_en: "Ready for Sale".to_string(),
                label_zh: "可售".to_string(),
            },
            LabeledOption {
                value: 2,
                code: "negotiating".to_string(),
                label_th: "อยู่ระหว่างเจรจา".to_string(),
                label_en: "In Negotiation".to_string(),
                label_zh: "洽谈中".to_string(),
            },
            LabeledOption {
                value: 3,
                code: "sold".to_string(),
                label_th: "ขายแล้ว".to_string(),
                label_en: "Sold Out".to_string(),
                label_zh: "已售出".to_string(),
            },
            LabeledOption {
                value: 4,
                code: "private".to_string(),
                label_th: "ส่วนตัว".to_string(),
                label_en: "Private".to_string(),
                label_zh: "私密".to_string(),
            },
        ],
        family_sizes: vec![
            LabeledOption {
                value: 1,
                code: "small".to_string(),
                label_th: "2-4 คน".to_string(),
                label_en: "2-4 people".to_string(),
                label_zh: "2-4 人".to_string(),
            },
            LabeledOption {
                value: 2,
                code: "medium".to_string(),
                label_th: "5-8 คน".to_string(),
                label_en: "5-8 people".to_string(),
                label_zh: "5-8 人".to_string(),
            },
            LabeledOption {
                value: 3,
                code: "large".to_string(),
                label_th: "มากกว่า 8 คน".to_string(),
                label_en: "More than 8 people".to_string(),
                label_zh: "8 人以上".to_string(),
            },
        ],
        furniture: FURNITURE_ITEMS.iter().map(|s| (*s).to_string()).collect(),
        central_services: CENTRAL_SERVICES.iter().map(|s| (*s).to_string()).collect(),
        currency_rates,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn contains_all_77_unique_thai_provinces() {
        assert_eq!(THAI_PROVINCES.len(), 77);
        let unique: HashSet<&str> = THAI_PROVINCES.iter().copied().collect();
        assert_eq!(unique.len(), 77);
        assert!(unique.contains("บึงกาฬ"));
        assert!(unique.contains("กรุงเทพมหานคร"));
        assert!(unique.contains("เชียงราย"));
    }

    #[test]
    fn reference_options_have_canonical_counts() {
        let opts = build_reference_options();
        assert_eq!(opts.property_types.len(), 3);
        assert_eq!(opts.statuses.len(), 4);
        assert_eq!(opts.family_sizes.len(), 3);
        assert_eq!(opts.furniture.len(), 9);
        assert_eq!(opts.central_services.len(), 5);
        assert_eq!(opts.currency_rates.get("THB"), Some(&1.0));
    }
}
