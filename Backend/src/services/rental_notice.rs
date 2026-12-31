//! What owners and tenants are told about a rented room.

use crate::services::notice::{thousands, Lang};
use chrono::{Datelike, NaiveDate};

pub enum RentalNews<'a> {
    /// For the owner
    Joined { tenant: &'a str },
    ReadMeters,
    Slip { total: i32 },
    /// For the tenant
    Bill { total: i32, due: NaiveDate, changed: bool },
    DueSoon { total: i32, due: NaiveDate },
    SlipRejected { note: &'a str },
    Paid { total: i32 },
    Ended { day: NaiveDate },
    /// For whoever did not do it
    Repair { title: &'a str },
    RepairAnswered { title: &'a str, status: &'a str, visit_on: Option<NaiveDate>, answer: &'a str },
    /// For both
    Late { total: i32, due: NaiveDate },
    Ending { day: NaiveDate },
}

const MONTHS_TH: [&str; 12] = [
    "ม.ค.", "ก.พ.", "มี.ค.", "เม.ย.", "พ.ค.", "มิ.ย.", "ก.ค.", "ส.ค.", "ก.ย.", "ต.ค.", "พ.ย.", "ธ.ค.",
];

pub fn day_text(day: NaiveDate, lang: Lang) -> String {
    match lang {
        Lang::Th => format!("{} {} {}", day.day(), MONTHS_TH[day.month0() as usize], day.year() + 543),
        Lang::En => day.format("%-d %b %Y").to_string(),
    }
}

impl RentalNews<'_> {
    pub fn kind(&self) -> &'static str {
        match self {
            Self::Joined { .. } => "rental_joined",
            Self::ReadMeters => "rental_meters",
            Self::Slip { .. } => "rental_slip",
            Self::Bill { .. } => "rental_bill",
            Self::DueSoon { .. } => "rental_due",
            Self::SlipRejected { .. } => "rental_slip_rejected",
            Self::Paid { .. } => "rental_paid",
            Self::Ended { .. } => "rental_ended",
            Self::Repair { .. } => "rental_repair",
            Self::RepairAnswered { .. } => "rental_repair_answered",
            Self::Late { .. } => "rental_late",
            Self::Ending { .. } => "rental_ending",
        }
    }

    pub fn action(&self, lang: Lang) -> &'static str {
        match self {
            Self::ReadMeters => lang.pick("จดมิเตอร์", "Enter the meters"),
            Self::Slip { .. } => lang.pick("ตรวจสลิป", "Check the slip"),
            Self::Bill { .. } | Self::DueSoon { .. } | Self::SlipRejected { .. } | Self::Paid { .. } | Self::Late { .. } => {
                lang.pick("เปิดบิล", "Open the bill")
            }
            Self::Repair { .. } | Self::RepairAnswered { .. } => lang.pick("ดูเรื่องแจ้งซ่อม", "Open the repair"),
            Self::Joined { .. } | Self::Ended { .. } | Self::Ending { .. } => {
                lang.pick("เปิดหน้าห้องเช่า", "Open the rental")
            }
        }
    }

    pub fn title(&self, room: &str, lang: Lang) -> String {
        let what = match self {
            Self::Joined { .. } => lang.pick("ผู้เช่าเข้าร่วมแล้ว", "Your tenant joined"),
            Self::ReadMeters => lang.pick("ถึงวันออกบิล รอเลขมิเตอร์", "Time to bill, the meters are missing"),
            Self::Slip { .. } => lang.pick("มีสลิปค่าเช่าให้ตรวจ", "A rent slip to check"),
            Self::Bill { changed: false, .. } => lang.pick("บิลค่าเช่ามาแล้ว", "Your rent bill is here"),
            Self::Bill { .. } => lang.pick("บิลค่าเช่ามีการแก้ไข", "Your rent bill changed"),
            Self::DueSoon { .. } => lang.pick("ใกล้ครบกำหนดค่าเช่า", "Your rent is due soon"),
            Self::SlipRejected { .. } => lang.pick("สลิปค่าเช่ายังไม่ผ่าน", "Your rent slip did not pass"),
            Self::Paid { .. } => lang.pick("ได้รับค่าเช่าแล้ว", "Your rent arrived"),
            Self::Ended { .. } => lang.pick("สิ้นสุดการเช่าแล้ว", "Your rental ended"),
            Self::Repair { .. } => lang.pick("มีเรื่องแจ้งซ่อม", "A new repair request"),
            Self::RepairAnswered { status: "planned", .. } => lang.pick("นัดซ่อมแล้ว", "A repair is planned"),
            Self::RepairAnswered { status: "done", .. } => lang.pick("ซ่อมเสร็จแล้ว", "A repair is done"),
            Self::RepairAnswered { .. } => lang.pick("ยกเลิกเรื่องแจ้งซ่อม", "A repair was cancelled"),
            Self::Late { .. } => lang.pick("ค่าเช่าเลยกำหนด", "Rent is late"),
            Self::Ending { .. } => lang.pick("สัญญาเช่าใกล้หมด", "The contract ends soon"),
        };
        format!("{what}: {room}")
    }

    pub fn body(&self, lang: Lang) -> String {
        let th = lang == Lang::Th;
        let baht = |n: i32| thousands(i64::from(n));
        let day = |d: &NaiveDate| day_text(*d, lang);
        match self {
            Self::Joined { tenant } if th => format!("{tenant} เห็นบิลและแจ้งซ่อมในบัญชีของตัวเองได้แล้ว"),
            Self::Joined { tenant } => format!("{tenant} can now see the bills and ask for repairs."),
            Self::ReadMeters => lang
                .pick("กรอกเลขมิเตอร์แล้วส่งบิลให้ผู้เช่า", "Enter the numbers, then send the bill.")
                .to_string(),
            Self::Slip { total } if th => format!("ยอด {} บาท เทียบกับบัญชีของคุณก่อนยืนยัน", baht(*total)),
            Self::Slip { total } => format!("{} THB. Compare it with your account before you confirm.", baht(*total)),
            Self::Bill { total, due, .. } | Self::DueSoon { total, due } if th => {
                format!("ยอด {} บาท จ่ายภายในวันที่ {}", baht(*total), day(due))
            }
            Self::Bill { total, due, .. } | Self::DueSoon { total, due } => {
                format!("{} THB, to pay by {}", baht(*total), day(due))
            }
            Self::Late { total, due } if th => format!("ยอด {} บาท ครบกำหนดเมื่อ {}", baht(*total), day(due)),
            Self::Late { total, due } => format!("{} THB was due on {}", baht(*total), day(due)),
            Self::SlipRejected { note } => note.to_string(),
            Self::Paid { total } if th => format!("ยอด {} บาท ใบเสร็จอยู่ในหน้าบิล", baht(*total)),
            Self::Paid { total } => format!("{} THB. The receipt is on the bill's page.", baht(*total)),
            Self::Ended { day: d } if th => format!("วันสุดท้ายคือ {} บิลเก่ายังเปิดดูได้", day(d)),
            Self::Ended { day: d } => format!("The last day is {}. Your old bills stay there to read.", day(d)),
            Self::Repair { title } => title.to_string(),
            Self::RepairAnswered { title, visit_on, answer, .. } => {
                let mut text = title.to_string();
                if let Some(d) = visit_on {
                    text.push_str(&format!(" ({})", day(d)));
                }
                if !answer.is_empty() {
                    text.push_str(&format!(": {answer}"));
                }
                text
            }
            Self::Ending { day: d } if th => format!("สัญญาหมดวันที่ {} คุยเรื่องต่อสัญญาไว้ก่อนได้เลย", day(d)),
            Self::Ending { day: d } => format!("It ends on {}. A good time to talk about a new one.", day(d)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_days_the_way_the_reader_does() {
        let day = NaiveDate::from_ymd_opt(2027, 2, 5).unwrap();
        assert_eq!(day_text(day, Lang::Th), "5 ก.พ. 2570");
        assert_eq!(day_text(day, Lang::En), "5 Feb 2027");
        let news = RentalNews::Bill { total: 8750, due: day, changed: false };
        assert_eq!(news.title("ห้อง 204", Lang::Th), "บิลค่าเช่ามาแล้ว: ห้อง 204");
        assert_eq!(news.body(Lang::Th), "ยอด 8,750 บาท จ่ายภายในวันที่ 5 ก.พ. 2570");
    }
}
