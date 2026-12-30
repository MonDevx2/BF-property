use rand::distributions::Alphanumeric;
use rand::Rng;

pub fn slugify(input: &str) -> String {
    let mut out = String::new();
    let mut prev_dash = false;
    for ch in input.trim().chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
            prev_dash = false;
        } else if (ch.is_whitespace() || matches!(ch, '-' | '_' | '/' | ',' | '.'))
            && !prev_dash
            && !out.is_empty()
        {
            out.push('-');
            prev_dash = true;
        }
    }
    let trimmed = out.trim_matches('-').to_string();
    let base = if trimmed.is_empty() {
        "property".to_string()
    } else if trimmed.len() > 64 {
        trimmed[..64].trim_end_matches('-').to_string()
    } else {
        trimmed
    };
    base
}

pub fn generate_unique_slug(name: &str) -> String {
    let base = slugify(name);
    let suffix: String = rand::thread_rng()
        .sample_iter(&Alphanumeric)
        .take(6)
        .map(|c| (c as char).to_ascii_lowercase())
        .collect();
    format!("{base}-{suffix}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slugifies_ascii_and_falls_back_for_thai_only() {
        assert_eq!(slugify("Luxury Villa, Bangkok!"), "luxury-villa-bangkok");
        assert_eq!(slugify("บ้านเดี่ยวเชียงใหม่"), "property");
        assert_eq!(
            slugify("Modern Condo / Sukhumvit 21"),
            "modern-condo-sukhumvit-21"
        );
    }

    #[test]
    fn generates_unique_slug_with_suffix() {
        let s1 = generate_unique_slug("Cozy Home");
        let s2 = generate_unique_slug("Cozy Home");
        assert!(s1.starts_with("cozy-home-"));
        assert_ne!(s1, s2);
    }
}
