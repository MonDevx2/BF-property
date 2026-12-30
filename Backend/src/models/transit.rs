use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct TransitStation {
    pub code: &'static str,
    pub line: &'static str,
    pub line_name: &'static str,
    pub line_color: &'static str,
    pub name_th: &'static str,
    pub name_en: &'static str,
    pub latitude: f64,
    pub longitude: f64,
}

pub const THAI_TRANSIT_STATIONS: &[TransitStation] = &[
    // BTS Sukhumvit Line
    TransitStation { code: "BTS_N8", line: "BTS_SUK", line_name: "BTS Sukhumvit", line_color: "#65A30D", name_th: "หมอชิต", name_en: "Mo Chit", latitude: 13.8025, longitude: 100.5536 },
    TransitStation { code: "BTS_N5", line: "BTS_SUK", line_name: "BTS Sukhumvit", line_color: "#65A30D", name_th: "อารีย์", name_en: "Ari", latitude: 13.7796, longitude: 100.5449 },
    TransitStation { code: "BTS_N2", line: "BTS_SUK", line_name: "BTS Sukhumvit", line_color: "#65A30D", name_th: "พญาไท", name_en: "Phaya Thai", latitude: 13.7568, longitude: 100.5338 },
    TransitStation { code: "BTS_N1", line: "BTS_SUK", line_name: "BTS Sukhumvit", line_color: "#65A30D", name_th: "ราชเทวี", name_en: "Ratchathewi", latitude: 13.7519, longitude: 100.5315 },
    TransitStation { code: "BTS_CEN", line: "BTS_SUK", line_name: "BTS Sukhumvit", line_color: "#65A30D", name_th: "สยาม", name_en: "Siam", latitude: 13.7456, longitude: 100.5341 },
    TransitStation { code: "BTS_E1", line: "BTS_SUK", line_name: "BTS Sukhumvit", line_color: "#65A30D", name_th: "ชิดลม", name_en: "Chit Lom", latitude: 13.7440, longitude: 100.5430 },
    TransitStation { code: "BTS_E2", line: "BTS_SUK", line_name: "BTS Sukhumvit", line_color: "#65A30D", name_th: "เพลินจิต", name_en: "Phloen Chit", latitude: 13.7431, longitude: 100.5491 },
    TransitStation { code: "BTS_E3", line: "BTS_SUK", line_name: "BTS Sukhumvit", line_color: "#65A30D", name_th: "นานา", name_en: "Nana", latitude: 13.7405, longitude: 100.5554 },
    TransitStation { code: "BTS_E4", line: "BTS_SUK", line_name: "BTS Sukhumvit", line_color: "#65A30D", name_th: "อโศก", name_en: "Asok", latitude: 13.7370, longitude: 100.5604 },
    TransitStation { code: "BTS_E5", line: "BTS_SUK", line_name: "BTS Sukhumvit", line_color: "#65A30D", name_th: "พร้อมพงษ์", name_en: "Phrom Phong", latitude: 13.7305, longitude: 100.5695 },
    TransitStation { code: "BTS_E6", line: "BTS_SUK", line_name: "BTS Sukhumvit", line_color: "#65A30D", name_th: "ทองหล่อ", name_en: "Thong Lo", latitude: 13.7244, longitude: 100.5785 },
    TransitStation { code: "BTS_E7", line: "BTS_SUK", line_name: "BTS Sukhumvit", line_color: "#65A30D", name_th: "เอกมัย", name_en: "Ekkamai", latitude: 13.7196, longitude: 100.5852 },
    TransitStation { code: "BTS_E9", line: "BTS_SUK", line_name: "BTS Sukhumvit", line_color: "#65A30D", name_th: "อ่อนนุช", name_en: "On Nut", latitude: 13.7058, longitude: 100.6011 },
    TransitStation { code: "BTS_E13", line: "BTS_SUK", line_name: "BTS Sukhumvit", line_color: "#65A30D", name_th: "บางนา", name_en: "Bang Na", latitude: 13.6683, longitude: 100.6046 },
    TransitStation { code: "BTS_N9", line: "BTS_SUK", line_name: "BTS Sukhumvit", line_color: "#65A30D", name_th: "ห้าแยกลาดพร้าว", name_en: "Ha Yaek Lat Phrao", latitude: 13.8165, longitude: 100.5612 },
    TransitStation { code: "BTS_N11", line: "BTS_SUK", line_name: "BTS Sukhumvit", line_color: "#65A30D", name_th: "รัชโยธิน", name_en: "Ratchayothin", latitude: 13.8300, longitude: 100.5701 },

    // BTS Silom Line
    TransitStation { code: "BTS_S2", line: "BTS_SIL", line_name: "BTS Silom", line_color: "#0F766E", name_th: "ศาลาแดง", name_en: "Sala Daeng", latitude: 13.7285, longitude: 100.5342 },
    TransitStation { code: "BTS_S3", line: "BTS_SIL", line_name: "BTS Silom", line_color: "#0F766E", name_th: "ช่องนนทรี", name_en: "Chong Nonsi", latitude: 13.7238, longitude: 100.5293 },
    TransitStation { code: "BTS_S6", line: "BTS_SIL", line_name: "BTS Silom", line_color: "#0F766E", name_th: "สะพานตากสิน", name_en: "Saphan Taksin", latitude: 13.7186, longitude: 100.5142 },
    TransitStation { code: "BTS_S7", line: "BTS_SIL", line_name: "BTS Silom", line_color: "#0F766E", name_th: "กรุงธนบุรี", name_en: "Krung Thon Buri", latitude: 13.7209, longitude: 100.5029 },
    TransitStation { code: "BTS_S8", line: "BTS_SIL", line_name: "BTS Silom", line_color: "#0F766E", name_th: "วงเวียนใหญ่", name_en: "Wongwian Yai", latitude: 13.7212, longitude: 100.4952 },
    TransitStation { code: "BTS_S12", line: "BTS_SIL", line_name: "BTS Silom", line_color: "#0F766E", name_th: "บางหว้า", name_en: "Bang Wa", latitude: 13.7207, longitude: 100.4577 },

    // MRT Blue Line
    TransitStation { code: "MRT_BL15", line: "MRT_BLUE", line_name: "MRT Blue", line_color: "#1D4ED8", name_th: "ลาดพร้าว", name_en: "Lat Phrao", latitude: 13.8062, longitude: 100.5738 },
    TransitStation { code: "MRT_BL17", line: "MRT_BLUE", line_name: "MRT Blue", line_color: "#1D4ED8", name_th: "สุทธิสาร", name_en: "Sutthisan", latitude: 13.7897, longitude: 100.5741 },
    TransitStation { code: "MRT_BL18", line: "MRT_BLUE", line_name: "MRT Blue", line_color: "#1D4ED8", name_th: "ห้วยขวาง", name_en: "Huai Khwang", latitude: 13.7785, longitude: 100.5735 },
    TransitStation { code: "MRT_BL20", line: "MRT_BLUE", line_name: "MRT Blue", line_color: "#1D4ED8", name_th: "พระราม 9", name_en: "Phra Ram 9", latitude: 13.7576, longitude: 100.5653 },
    TransitStation { code: "MRT_BL21", line: "MRT_BLUE", line_name: "MRT Blue", line_color: "#1D4ED8", name_th: "เพชรบุรี", name_en: "Phetchaburi", latitude: 13.7491, longitude: 100.5629 },
    TransitStation { code: "MRT_BL22", line: "MRT_BLUE", line_name: "MRT Blue", line_color: "#1D4ED8", name_th: "สุขุมวิท", name_en: "Sukhumvit", latitude: 13.7377, longitude: 100.5612 },
    TransitStation { code: "MRT_BL23", line: "MRT_BLUE", line_name: "MRT Blue", line_color: "#1D4ED8", name_th: "ศูนย์สิริกิติ์", name_en: "Queen Sirikit NCC", latitude: 13.7233, longitude: 100.5600 },
    TransitStation { code: "MRT_BL26", line: "MRT_BLUE", line_name: "MRT Blue", line_color: "#1D4ED8", name_th: "สีลม", name_en: "Si Lom", latitude: 13.7294, longitude: 100.5364 },
    TransitStation { code: "MRT_BL27", line: "MRT_BLUE", line_name: "MRT Blue", line_color: "#1D4ED8", name_th: "สามย่าน", name_en: "Sam Yan", latitude: 13.7329, longitude: 100.5297 },

    // MRT Yellow & Pink & Purple Lines
    TransitStation { code: "MRT_YL01", line: "MRT_YELLOW", line_name: "MRT Yellow", line_color: "#EAB308", name_th: "ลาดพร้าว (เหลือง)", name_en: "Lat Phrao (Yellow)", latitude: 13.8065, longitude: 100.5750 },
    TransitStation { code: "MRT_YL11", line: "MRT_YELLOW", line_name: "MRT Yellow", line_color: "#EAB308", name_th: "หัวหมาก", name_en: "Hua Mak", latitude: 13.7380, longitude: 100.6455 },
    TransitStation { code: "MRT_YL23", line: "MRT_YELLOW", line_name: "MRT Yellow", line_color: "#EAB308", name_th: "สำโรง (เหลือง)", name_en: "Samrong (Yellow)", latitude: 13.6461, longitude: 100.5960 },
    TransitStation { code: "MRT_PK16", line: "MRT_PINK", line_name: "MRT Pink", line_color: "#EC4899", name_th: "วัดพระศรีมหาธาตุ", name_en: "Wat Phra Sri Mahathat", latitude: 13.8758, longitude: 100.5966 },
    TransitStation { code: "MRT_PK24", line: "MRT_PINK", line_name: "MRT Pink", line_color: "#EC4899", name_th: "รามอินทรา กม.9", name_en: "Ram Inthra Kor Mor 9", latitude: 13.8352, longitude: 100.6634 },
    TransitStation { code: "MRT_PP01", line: "MRT_PURPLE", line_name: "MRT Purple", line_color: "#7C3AED", name_th: "คลองบางไผ่", name_en: "Khlong Bang Phai", latitude: 13.8772, longitude: 100.4114 },
    TransitStation { code: "MRT_PP16", line: "MRT_PURPLE", line_name: "MRT Purple", line_color: "#7C3AED", name_th: "เตาปูน", name_en: "Tao Poon", latitude: 13.8062, longitude: 100.5308 },

    // ARL & SRT Red Line
    TransitStation { code: "ARL_A6", line: "ARL", line_name: "Airport Rail Link", line_color: "#DC2626", name_th: "มักกะสัน", name_en: "Makkasan", latitude: 13.7510, longitude: 100.5612 },
    TransitStation { code: "ARL_A5", line: "ARL", line_name: "Airport Rail Link", line_color: "#DC2626", name_th: "รามคำแหง", name_en: "Ramkhamhaeng", latitude: 13.7429, longitude: 100.6001 },
    TransitStation { code: "ARL_A1", line: "ARL", line_name: "Airport Rail Link", line_color: "#DC2626", name_th: "สุวรรณภูมิ", name_en: "Suvarnabhumi", latitude: 13.6929, longitude: 100.7501 },
    TransitStation { code: "SRT_RN01", line: "SRT_RED", line_name: "SRT Red Line", line_color: "#991B1B", name_th: "กรุงเทพอภิวัฒน์", name_en: "Krung Thep Aphiwat", latitude: 13.8041, longitude: 100.5419 },
    TransitStation { code: "SRT_RN06", line: "SRT_RED", line_name: "SRT Red Line", line_color: "#991B1B", name_th: "ดอนเมือง", name_en: "Don Mueang", latitude: 13.9209, longitude: 100.6009 },
];

pub fn find_transit_station(code: &str) -> Option<&'static TransitStation> {
    let norm = code.trim();
    THAI_TRANSIT_STATIONS
        .iter()
        .find(|s| s.code.eq_ignore_ascii_case(norm))
}

pub fn haversine_km(lat1: f64, lng1: f64, lat2: f64, lng2: f64) -> f64 {
    let earth_radius_km = 6371.0_f64;
    let d_lat = (lat2 - lat1).to_radians();
    let d_lng = (lng2 - lng1).to_radians();
    let a = (d_lat / 2.0).sin().powi(2)
        + lat1.to_radians().cos() * lat2.to_radians().cos() * (d_lng / 2.0).sin().powi(2);
    let c = 2.0 * a.sqrt().min(1.0).asin();
    earth_radius_km * c
}
