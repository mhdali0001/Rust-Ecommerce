//! Small text, number and form helpers shared by every module.

use serde_json::Value;

/// Escapes text for HTML content and attribute values.
pub fn esc(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 8);
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(c),
        }
    }
    out
}

/// Trims and shortens text to what its database column can hold (counted in characters).
pub fn cut(s: &str, len: usize) -> String {
    s.trim().chars().take(len).collect()
}

/// An empty string becomes NULL in the database.
pub fn none_if_empty(s: String) -> Option<String> {
    (!s.is_empty()).then_some(s)
}

pub fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

/// Arabic and Persian digits and separators to Latin ones: «٣٣٫٥» → "33.5".
pub fn latin_digits(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            '٠'..='٩' => char::from(b'0' + (c as u32 - '٠' as u32) as u8),
            '۰'..='۹' => char::from(b'0' + (c as u32 - '۰' as u32) as u8),
            '٫' => '.',
            '،' => ',',
            _ => c,
        })
        .collect()
}

/// A typed amount to a valid price: 0 to 9,999,999,999 with two decimals. A comma counts as the decimal point.
pub fn to_money(s: &str) -> f64 {
    let v: f64 = latin_digits(s.trim()).replace(',', ".").parse().unwrap_or(0.0);
    if v.is_finite() { round2(v).clamp(0.0, 9_999_999_999.0) } else { 0.0 }
}

/// 1234567.5 with `decimals = 2` → "1,234,567.50"
pub fn number_format(v: f64, decimals: usize) -> String {
    let s = format!("{:.*}", decimals, v.abs());
    let (int, frac) = s.split_once('.').unwrap_or((&s, ""));
    let mut grouped = String::new();
    for (i, c) in int.chars().enumerate() {
        if i > 0 && (int.len() - i).is_multiple_of(3) {
            grouped.push(',');
        }
        grouped.push(c);
    }
    let is_zero = s.chars().all(|c| c == '0' || c == '.');
    let sign = if v < 0.0 && !is_zero { "-" } else { "" };
    if frac.is_empty() { format!("{sign}{grouped}") } else { format!("{sign}{grouped}.{frac}") }
}

pub fn n(v: i64) -> String {
    number_format(v as f64, 0)
}

/// Amount without a needless ".00", followed by the currency when there is one.
pub fn money(v: f64, currency: &str) -> String {
    let s = number_format(v, 2);
    let s = s.strip_suffix(".00").unwrap_or(&s);
    if currency.is_empty() { s.to_owned() } else { format!("{s} {currency}") }
}

/// The counted noun in correct Arabic: منتج واحد، منتجان، 3 منتجات، 11 منتجاً، 100 منتج.
pub fn ar_count(count: i64, [one, two, few, many, single]: [&str; 5]) -> String {
    match (count, count % 100) {
        (1, _) => one.to_owned(),
        (2, _) => two.to_owned(),
        (_, 3..=10) => format!("{} {few}", n(count)),
        (_, 11..) => format!("{} {many}", n(count)),
        _ => format!("{} {single}", n(count)),
    }
}

/// URL text from a name: «باقة ورد جوري» → "باقة-ورد-جوري". Removes diacritics and tatweel.
pub fn slugify(s: &str) -> String {
    let mut out = String::new();
    for c in s.trim().to_lowercase().chars() {
        if matches!(c, '\u{0610}'..='\u{061A}' | '\u{064B}'..='\u{065F}' | '\u{0670}' | '\u{0640}' | '\u{0300}'..='\u{036F}') {
            continue;
        }
        if c.is_alphanumeric() {
            out.push(c);
        } else if !out.is_empty() && !out.ends_with('-') {
            out.push('-');
        }
    }
    out.chars().take(70).collect::<String>().trim_matches('-').to_owned()
}

pub fn encode(s: &str) -> String {
    use percent_encoding::{AsciiSet, NON_ALPHANUMERIC, utf8_percent_encode};
    const SET: &AsciiSet = &NON_ALPHANUMERIC.remove(b'-').remove(b'_').remove(b'.').remove(b'~');
    utf8_percent_encode(s, SET).to_string()
}

pub fn random_hex(bytes: usize) -> String {
    let mut buf = vec![0u8; bytes];
    rand::fill(&mut buf[..]);
    hex::encode(buf)
}

pub fn hmac_hex(secret: &str, message: &str) -> String {
    use hmac::Mac;
    let mut mac = hmac::Hmac::<sha2::Sha256>::new_from_slice(secret.as_bytes()).expect("HMAC accepts any key length");
    mac.update(message.as_bytes());
    hex::encode(mac.finalize().into_bytes())
}

/// Compares two strings without revealing through timing where they differ.
pub fn same(a: &str, b: &str) -> bool {
    a.len() == b.len() && a.bytes().zip(b.bytes()).fold(0, |acc, (x, y)| acc | (x ^ y)) == 0
}

pub fn unix_now() -> i64 {
    chrono::Utc::now().timestamp()
}

/// Form input as JSON: values may arrive as strings, numbers or booleans, so every read is tolerant.
#[derive(Debug, Clone, Default)]
pub struct Input(pub Value);

impl Input {
    pub fn str(&self, key: &str) -> String {
        text(self.0.get(key))
    }

    pub fn cut(&self, key: &str, len: usize) -> String {
        cut(&self.str(key), len)
    }

    /// The whole number at the start of the value, or 0.
    pub fn int(&self, key: &str) -> i64 {
        int(self.0.get(key))
    }

    /// A row id: `None` when missing, zero or negative.
    pub fn id(&self, key: &str) -> Option<i64> {
        Some(self.int(key)).filter(|id| *id > 0)
    }

    pub fn money(&self, key: &str) -> f64 {
        to_money(&self.str(key))
    }

    /// `None` when the field was left empty, which means "unknown" rather than zero.
    pub fn money_opt(&self, key: &str) -> Option<f64> {
        let s = self.str(key);
        (!s.trim().is_empty()).then(|| to_money(&s))
    }

    pub fn flag(&self, key: &str) -> bool {
        matches!(self.str(key).as_str(), "1" | "true" | "on")
    }

    pub fn list(&self, key: &str) -> Vec<Value> {
        match self.0.get(key) {
            Some(Value::Array(items)) => items.clone(),
            Some(Value::Object(map)) => map.values().cloned().collect(),
            _ => Vec::new(),
        }
    }

    pub fn ints(&self, key: &str) -> Vec<i64> {
        self.list(key).iter().map(|v| int(Some(v))).collect()
    }

    pub fn strings(&self, key: &str) -> Vec<String> {
        self.list(key).iter().map(|v| text(Some(v))).collect()
    }
}

pub fn text(v: Option<&Value>) -> String {
    match v {
        Some(Value::String(s)) => s.clone(),
        Some(Value::Number(n)) => n.to_string(),
        Some(Value::Bool(b)) => (if *b { "1" } else { "0" }).to_owned(),
        _ => String::new(),
    }
}

fn int(v: Option<&Value>) -> i64 {
    let s = latin_digits(text(v).trim());
    let end = s.char_indices().find(|(i, c)| !(c.is_ascii_digit() || (*i == 0 && *c == '-'))).map_or(s.len(), |(i, _)| i);
    s[..end].parse().unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn money_is_parsed_and_formatted() {
        assert_eq!(to_money("12,5"), 12.5);
        assert_eq!(to_money("١٢٫٥"), 12.5);
        assert_eq!(to_money("-4"), 0.0);
        assert_eq!(to_money("abc"), 0.0);
        assert_eq!(money(1234567.0, "ل.س"), "1,234,567 ل.س");
        assert_eq!(money(1234.5, ""), "1,234.50");
        assert_eq!(number_format(-0.001, 2), "0.00");
        assert_eq!(number_format(999.0, 0), "999");
    }

    #[test]
    fn slugs_drop_diacritics_and_symbols() {
        assert_eq!(slugify("  باقةُ وردٍ — جوري! "), "باقة-ورد-جوري");
        assert_eq!(slugify("Oud & Amber 50ml"), "oud-amber-50ml");
        assert_eq!(slugify("!!!"), "");
    }

    #[test]
    fn arabic_counts() {
        let p = ["منتج واحد", "منتجان", "منتجات", "منتجاً", "منتج"];
        assert_eq!(ar_count(1, p), "منتج واحد");
        assert_eq!(ar_count(2, p), "منتجان");
        assert_eq!(ar_count(7, p), "7 منتجات");
        assert_eq!(ar_count(82, p), "82 منتجاً");
        assert_eq!(ar_count(100, p), "100 منتج");
    }

    #[test]
    fn input_accepts_strings_and_numbers() {
        let i = Input(json!({"a": "12", "b": 12, "c": "", "d": true, "e": "٥", "l": ["1", 2]}));
        assert_eq!((i.int("a"), i.int("b"), i.int("e"), i.int("missing")), (12, 12, 5, 0));
        assert_eq!(i.money_opt("c"), None);
        assert!(i.flag("d"));
        assert_eq!(i.ints("l"), vec![1, 2]);
    }
}
