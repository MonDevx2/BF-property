//! The text inside a Thai PromptPay QR code (EMVCo merchant-presented mode).

/// A mobile number (10 digits), a national or tax ID (13) or an e-wallet (15) as PromptPay writes it
fn account(id: &str) -> Option<(&'static str, String)> {
    let digits: String = id.chars().filter(char::is_ascii_digit).collect();
    match digits.len() {
        10 if digits.starts_with('0') => Some(("01", format!("0066{}", &digits[1..]))),
        13 => Some(("02", digits)),
        15 => Some(("03", digits)),
        _ => None,
    }
}

pub fn is_valid_id(id: &str) -> bool {
    account(id).is_some()
}

/// `None` when the ID is not one of PromptPay's three kinds
pub fn payload(id: &str, baht: i64) -> Option<String> {
    let field = |tag: &str, value: &str| format!("{tag}{:02}{value}", value.len());
    let (kind, number) = account(id)?;
    let merchant = field("00", "A000000677010111") + &field(kind, &number);
    let text = [
        field("00", "01"),
        // 12: for one payment of a fixed amount
        field("01", "12"),
        field("29", &merchant),
        field("58", "TH"),
        field("53", "764"),
        field("54", &format!("{baht}.00")),
        "6304".to_string(),
    ]
    .concat();
    let crc = crc16(text.as_bytes());
    Some(format!("{text}{crc:04X}"))
}

/// CRC-16/CCITT-FALSE
fn crc16(bytes: &[u8]) -> u16 {
    bytes.iter().fold(0xFFFF, |crc, b| {
        (0..8).fold(crc ^ (u16::from(*b) << 8), |c, _| {
            if c & 0x8000 != 0 { (c << 1) ^ 0x1021 } else { c << 1 }
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_the_account_the_amount_and_the_checksum() {
        assert_eq!(
            payload("081-234-5678", 199).unwrap(),
            "00020101021229370016A000000677010111011300668123456785802TH53037645406199.006304205F"
        );
        // A known sample of the same standard
        assert_eq!(
            crc16(b"00020101021229370016A000000677010111011300660000000005802TH530376454044.226304"),
            0xE469
        );
    }

    #[test]
    fn knows_the_kinds_of_id() {
        for good in ["0812345678", "1234567890123", "123456789012345"] {
            assert!(is_valid_id(good), "{good}");
        }
        for bad in ["", "812345678", "1812345678", "12345678901"] {
            assert!(!is_valid_id(bad), "{bad}");
        }
    }
}
