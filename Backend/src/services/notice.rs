//! What people are told, in one place: the in-app notification, the push and the mail all read it.

use crate::services::rental_notice::RentalNews;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    Th,
    /// English also serves readers of the Chinese pages. Their app shows its own Chinese titles.
    En,
}

impl Lang {
    pub fn of(locale: &str) -> Self {
        match locale {
            "en" | "zh" => Self::En,
            _ => Self::Th,
        }
    }

    pub fn pick<'a>(self, th: &'a str, en: &'a str) -> &'a str {
        match self {
            Self::Th => th,
            Self::En => en,
        }
    }
}

pub enum Notice<'a> {
    ChatMessage {
        from: &'a str,
        preview: &'a str,
        room_id: Uuid,
    },
    ViewingCard {
        confirmed: bool,
        details: &'a str,
        room_id: Uuid,
    },
    NewInquiry {
        listing: &'a str,
        from: &'a str,
    },
    InquiryReply {
        listing: &'a str,
        from: &'a str,
        message: &'a str,
    },
    Appointment {
        listing: &'a str,
        status: &'a str,
    },
    AgencyInvitation {
        agency: &'a str,
    },
    LeadTransferred {
        contact: &'a str,
    },
    RoleDecided {
        approved: bool,
        note: Option<&'a str>,
    },
    ListingApproved {
        listing: &'a str,
        slug: &'a str,
    },
    ListingRejected {
        listing: &'a str,
        note: &'a str,
        id: Uuid,
    },
    ListingVerified {
        listing: &'a str,
        slug: &'a str,
    },
    ListingsCheck {
        listing: &'a str,
        count: i64,
        days: i32,
    },
    ListingsHidden {
        listing: &'a str,
        count: i64,
    },
    /// For the admins
    BoostSlip {
        listing: &'a str,
    },
    BoostStarted {
        listing: &'a str,
        days: i16,
    },
    BoostRejected {
        listing: &'a str,
        note: &'a str,
    },
    SavedSearch {
        search: &'a str,
        listing: &'a str,
        province: &'a str,
        price: i64,
        slug: &'a str,
    },
    PriceDrop {
        listing: &'a str,
        old_price: i64,
        price: i64,
        slug: &'a str,
    },
    Hotel {
        kind: &'static str,
        details: &'a str,
        booking_id: Uuid,
    },
    Rental {
        room: &'a str,
        link: String,
        news: RentalNews<'a>,
    },
}

/// 1234567 as 1,234,567
pub fn thousands(n: i64) -> String {
    let digits = n.unsigned_abs().to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3 + 1);
    if n < 0 {
        out.push('-');
    }
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

impl Notice<'_> {
    /// Stable names. The web and the app choose the icon and the title by them.
    pub fn kind(&self) -> &'static str {
        match self {
            Self::ChatMessage { .. } => "chat_message",
            Self::ViewingCard { .. } => "viewing_update",
            Self::NewInquiry { .. } => "new_inquiry",
            Self::InquiryReply { .. } => "inquiry_reply",
            Self::Appointment { .. } => "appointment_update",
            Self::AgencyInvitation { .. } => "agency_invitation",
            Self::LeadTransferred { .. } => "lead_transferred",
            Self::RoleDecided { approved: true, .. } => "role_approved",
            Self::RoleDecided { .. } => "role_rejected",
            Self::ListingApproved { .. } => "listing_approved",
            Self::ListingRejected { .. } => "listing_rejected",
            Self::ListingVerified { .. } => "property_verified",
            Self::ListingsCheck { .. } => "listing_check",
            Self::ListingsHidden { .. } => "listing_hidden",
            Self::BoostSlip { .. } => "boost_slip",
            Self::BoostStarted { .. } => "boost_started",
            Self::BoostRejected { .. } => "boost_rejected",
            Self::SavedSearch { .. } => "saved_search_match",
            Self::PriceDrop { .. } => "price_drop",
            Self::Hotel { kind, .. } => kind,
            Self::Rental { news, .. } => news.kind(),
        }
    }

    /// The page that opens on a tap, from the site's own root
    pub fn link(&self) -> String {
        match self {
            Self::ChatMessage { room_id, .. } | Self::ViewingCard { room_id, .. } => {
                format!("/chat?room={room_id}")
            }
            Self::NewInquiry { .. } | Self::InquiryReply { .. } | Self::Appointment { .. } => {
                "/inquiries".to_string()
            }
            Self::AgencyInvitation { .. } => "/agency".to_string(),
            Self::LeadTransferred { .. } => "/crm".to_string(),
            Self::RoleDecided { .. } => "/profile".to_string(),
            Self::ListingRejected { id, .. } => format!("/listings/{id}/edit"),
            Self::BoostSlip { .. } => "/admin".to_string(),
            Self::ListingsCheck { .. }
            | Self::ListingsHidden { .. }
            | Self::BoostStarted { .. }
            | Self::BoostRejected { .. } => {
                "/my-properties".to_string()
            }
            Self::ListingApproved { slug, .. }
            | Self::ListingVerified { slug, .. }
            | Self::SavedSearch { slug, .. }
            | Self::PriceDrop { slug, .. } => format!("/properties/{slug}"),
            Self::Hotel { booking_id, .. } => format!("/hotel-bookings/{booking_id}"),
            Self::Rental { link, .. } => link.clone(),
        }
    }

    /// The label of the button in the mail
    pub fn action(&self, lang: Lang) -> &'static str {
        match self {
            Self::ChatMessage { .. } | Self::ViewingCard { .. } => lang.pick("เปิดแชท", "Open the chat"),
            Self::NewInquiry { .. } | Self::InquiryReply { .. } | Self::Appointment { .. } => {
                lang.pick("ดูข้อความ", "Read the message")
            }
            Self::Hotel { .. } => lang.pick("ดูการจอง", "View the booking"),
            Self::Rental { news, .. } => news.action(lang),
            Self::ListingRejected { .. } => lang.pick("แก้ประกาศ", "Edit the listing"),
            Self::ListingsCheck { .. } | Self::ListingsHidden { .. } => {
                lang.pick("ตอบในหน้าประกาศของฉัน", "Answer on My listings")
            }
            Self::AgencyInvitation { .. }
            | Self::LeadTransferred { .. }
            | Self::RoleDecided { .. } => lang.pick("เปิด BF-property", "Open BF-property"),
            Self::BoostSlip { .. } => lang.pick("ตรวจสลิป", "Check the slip"),
            Self::BoostStarted { .. } | Self::BoostRejected { .. } => {
                lang.pick("เปิดประกาศของฉัน", "Open My listings")
            }
            _ => lang.pick("ดูประกาศ", "View the listing"),
        }
    }

    pub fn title(&self, lang: Lang) -> String {
        let th = lang == Lang::Th;
        match self {
            Self::ChatMessage { from, .. } if th => format!("ข้อความใหม่จาก {from}"),
            Self::ChatMessage { from, .. } => format!("New message from {from}"),
            Self::ViewingCard { confirmed, .. } => lang
                .pick(
                    if *confirmed { "ยืนยันนัดดูทรัพย์แล้ว" } else { "ไม่สะดวกตามนัดดูทรัพย์" },
                    if *confirmed {
                        "Viewing appointment confirmed"
                    } else {
                        "Viewing appointment declined"
                    },
                )
                .to_string(),
            Self::NewInquiry { listing, .. } if th => format!("มีผู้สนใจ {listing}"),
            Self::NewInquiry { listing, .. } => format!("New inquiry on {listing}"),
            Self::InquiryReply { listing, .. } if th => format!("ข้อความตอบกลับเรื่อง {listing}"),
            Self::InquiryReply { listing, .. } => format!("New reply on {listing}"),
            Self::Appointment { listing, status } => {
                let state = match *status {
                    "confirmed" => lang.pick("ยืนยันนัดดูทรัพย์แล้ว", "Viewing confirmed"),
                    "declined" => lang.pick("ไม่สะดวกตามนัดดูทรัพย์", "Viewing declined"),
                    "completed" => lang.pick("ดูทรัพย์เรียบร้อยแล้ว", "Viewing completed"),
                    _ => lang.pick("นัดดูทรัพย์กำลังรอยืนยัน", "Viewing waiting for an answer"),
                };
                format!("{state}: {listing}")
            }
            Self::AgencyInvitation { agency } if th => format!("{agency} ชวนคุณเข้าทีม"),
            Self::AgencyInvitation { agency } => format!("Invitation from {agency}"),
            Self::LeadTransferred { contact } if th => format!("มีลูกค้าใหม่ส่งต่อมาให้คุณ: {contact}"),
            Self::LeadTransferred { contact } => format!("New customer: {contact}"),
            Self::RoleDecided { approved: true, .. } => {
                lang.pick("ใบสมัครผ่านแล้ว", "Your application was approved").to_string()
            }
            Self::RoleDecided { .. } => {
                lang.pick("ใบสมัครยังไม่ผ่าน", "Your application was turned down").to_string()
            }
            Self::ListingApproved { listing, .. } if th => format!("ประกาศขึ้นเว็บแล้ว: {listing}"),
            Self::ListingApproved { listing, .. } => format!("Listing published: {listing}"),
            Self::ListingRejected { listing, .. } if th => format!("ประกาศต้องแก้ไข: {listing}"),
            Self::ListingRejected { listing, .. } => format!("Listing needs changes: {listing}"),
            Self::ListingVerified { listing, .. } if th => format!("ประกาศได้รับการยืนยัน: {listing}"),
            Self::ListingVerified { listing, .. } => format!("Verified listing badge: {listing}"),
            Self::ListingsCheck { listing, count: 1, .. } if th => format!("{listing} ยังว่างอยู่ไหม"),
            Self::ListingsCheck { listing, count: 1, .. } => format!("Is {listing} still available?"),
            Self::ListingsCheck { count, .. } if th => format!("ประกาศ {count} รายการยังว่างอยู่ไหม"),
            Self::ListingsCheck { count, .. } => format!("Are your {count} listings still available?"),
            Self::ListingsHidden { listing, count: 1 } if th => format!("ซ่อนประกาศแล้ว: {listing}"),
            Self::ListingsHidden { listing, count: 1 } => format!("Listing hidden: {listing}"),
            Self::ListingsHidden { count, .. } if th => format!("ซ่อนประกาศ {count} รายการแล้ว"),
            Self::ListingsHidden { count, .. } => format!("{count} listings are hidden"),
            Self::BoostSlip { listing } if th => format!("มีสลิปค่าดันประกาศให้ตรวจ: {listing}"),
            Self::BoostSlip { listing } => format!("A boost payment to check: {listing}"),
            Self::BoostStarted { listing, .. } if th => format!("ดันประกาศแล้ว: {listing}"),
            Self::BoostStarted { listing, .. } => format!("Your listing is boosted: {listing}"),
            Self::BoostRejected { listing, .. } if th => format!("สลิปค่าดันประกาศยังไม่ผ่าน: {listing}"),
            Self::BoostRejected { listing, .. } => format!("The boost payment did not pass: {listing}"),
            Self::SavedSearch { search, .. } if th => format!("ประกาศใหม่ตรงกับ \"{search}\""),
            Self::SavedSearch { search, .. } => format!("New match for \"{search}\""),
            Self::PriceDrop { listing, .. } if th => format!("ลดราคา: {listing}"),
            Self::PriceDrop { listing, .. } => format!("Price dropped: {listing}"),
            Self::Rental { room, news, .. } => news.title(room, lang),
            Self::Hotel { kind, .. } => match *kind {
                "hotel_booking_received" => lang.pick(
                    "โรงแรมได้รับการจองแล้ว จ่ายมัดจำเพื่อยืนยันห้อง",
                    "The hotel has your booking. Pay the deposit to keep the room",
                ),
                "hotel_confirmed" => {
                    lang.pick("โรงแรมยืนยันการจองแล้ว", "Your hotel booking is confirmed")
                }
                "hotel_cancelled" => {
                    lang.pick("การจองโรงแรมถูกยกเลิก", "Your hotel booking was cancelled")
                }
                "hotel_slip_rejected" => lang.pick(
                    "โรงแรมรับสลิปนี้ไม่ได้",
                    "The hotel could not accept your payment slip",
                ),
                "hotel_refunded" => {
                    lang.pick("โรงแรมโอนเงินคืนแล้ว", "The hotel has sent your refund")
                }
                _ => lang.pick(
                    "โรงแรมไม่ได้รับการจองนี้ กรุณาจองใหม่",
                    "The hotel did not receive your booking, please book again",
                ),
            }
            .to_string(),
        }
    }

    pub fn body(&self, lang: Lang) -> String {
        let th = lang == Lang::Th;
        match self {
            Self::ChatMessage { preview, .. } => preview.to_string(),
            Self::ViewingCard { details, .. } | Self::Hotel { details, .. } => details.to_string(),
            Self::Rental { news, .. } => news.body(lang),
            Self::NewInquiry { from, .. } if th => format!("{from} ส่งข้อความถึงคุณ"),
            Self::NewInquiry { from, .. } => format!("{from} sent you a message"),
            Self::InquiryReply { from, message, .. } => format!("{from}: {message}"),
            Self::Appointment { listing, .. } if th => format!("นัดดู {listing} มีการเปลี่ยนแปลง"),
            Self::Appointment { listing, .. } => format!("Your viewing of {listing} was updated."),
            Self::AgencyInvitation { agency } => agency.to_string(),
            Self::LeadTransferred { contact } => contact.to_string(),
            Self::RoleDecided { note: Some(note), .. } => note.to_string(),
            Self::RoleDecided { .. } => lang
                .pick("เครื่องมือใหม่ของคุณพร้อมใช้แล้ว", "Your new tools are ready to use.")
                .to_string(),
            Self::ListingApproved { .. } => lang
                .pick(
                    "ประกาศผ่านการตรวจแล้ว ทุกคนเห็นได้",
                    "Your listing passed the review and is now public.",
                )
                .to_string(),
            Self::ListingRejected { note, .. } => note.to_string(),
            Self::ListingVerified { .. } => lang
                .pick(
                    "ประกาศของคุณมีเครื่องหมายยืนยันแล้ว",
                    "Your listing now shows the verified badge.",
                )
                .to_string(),
            Self::ListingsCheck { days, .. } if th => {
                format!("กดยืนยันภายใน {days} วัน ถ้าไม่มีคำตอบ ระบบจะซ่อนประกาศไว้ก่อน")
            }
            Self::ListingsCheck { days, .. } => {
                format!("Please answer within {days} days. Without an answer the listing is hidden for now.")
            }
            Self::ListingsHidden { .. } => lang
                .pick(
                    "ยังไม่มีคำตอบว่ายังว่างอยู่ไหม กดยืนยันแล้วประกาศจะกลับมาทันที",
                    "We did not hear whether it is still available. Confirm it and it is back at once.",
                )
                .to_string(),
            Self::BoostSlip { .. } => lang
                .pick("เทียบยอดกับบัญชีรับเงินก่อนอนุมัติ", "Compare it with the account before you approve.")
                .to_string(),
            Self::BoostStarted { days, .. } if th => format!("ได้รับเงินแล้ว ประกาศจะอยู่ด้านบน {days} วัน"),
            Self::BoostStarted { days, .. } => {
                format!("The payment arrived. The listing stays on top for {days} days.")
            }
            Self::BoostRejected { note, .. } => note.to_string(),
            Self::SavedSearch { listing, province, price, .. } if th => {
                format!("{listing} ({province}) ราคา {} บาท", thousands(*price))
            }
            Self::SavedSearch { listing, province, price, .. } => {
                format!("{listing} in {province}, {} THB", thousands(*price))
            }
            Self::PriceDrop { listing, old_price, price, .. } if th => format!(
                "{listing} ลดจาก {} เหลือ {} บาท",
                thousands(*old_price),
                thousands(*price)
            ),
            Self::PriceDrop { listing, old_price, price, .. } => format!(
                "{listing} went from {} to {} THB",
                thousands(*old_price),
                thousands(*price)
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn groups_digits() {
        for (n, want) in [(0, "0"), (999, "999"), (1000, "1,000"), (8_500_000, "8,500,000"), (-1234, "-1,234")] {
            assert_eq!(thousands(n), want);
        }
    }

    #[test]
    fn speaks_the_readers_language() {
        let n = Notice::PriceDrop { listing: "บ้านสวน", old_price: 2_000_000, price: 1_900_000, slug: "home-1" };
        assert_eq!(n.title(Lang::of("th")), "ลดราคา: บ้านสวน");
        assert_eq!(n.body(Lang::of("th")), "บ้านสวน ลดจาก 2,000,000 เหลือ 1,900,000 บาท");
        assert_eq!(n.title(Lang::of("zh")), "Price dropped: บ้านสวน");
        assert_eq!(n.link(), "/properties/home-1");
    }
}
