//! Shop settings kept in the `settings` table, and the two storage locations.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::{Connection, MySqlConnection};

use crate::bail_user;
use crate::db::Fetch;
use crate::error::Result;
use crate::util::{Input, money, number_format, random_hex, round2, to_money};

const DEFAULTS: &[(&str, &str)] = &[
    ("shop_name", "AROMENZA"),
    ("currency", "₺"),
    ("shop_phone", ""),
    ("shop_address", ""),
    ("invoice_footer", "شكراً لزيارتكم"),
    ("store_enabled", "1"),
    ("store_whatsapp", ""),
    ("store_tagline", "عطور وهدايا مختارة"),
    ("store_hide_out", "0"),
    ("store_instagram", ""),
    ("usd_rate", ""),
    ("usd_rate_at", ""),
    ("usd_rate_src", ""),
    // 0 = no returns. Delivery fees are in the shop currency (from/to, by area).
    ("return_days", "3"),
    ("ship_days_min", "2"),
    ("ship_days_max", "4"),
    ("ship_fee_min", ""),
    ("ship_fee_max", ""),
];

#[derive(Debug, Clone, Default)]
pub struct Settings(HashMap<String, String>);

impl Settings {
    pub async fn load(c: &mut MySqlConnection) -> Result<Self> {
        #[derive(Deserialize)]
        struct Row {
            name: String,
            value: Option<String>,
        }
        let mut map: HashMap<String, String> = DEFAULTS.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect();
        for r in sqlx::query("SELECT `name`, `value` FROM settings").all::<Row>(c).await? {
            map.insert(r.name, r.value.unwrap_or_default());
        }
        Ok(Self(map))
    }

    pub fn get(&self, key: &str) -> &str {
        self.0.get(key).map_or("", String::as_str)
    }

    pub fn int(&self, key: &str) -> i64 {
        self.get(key).trim().parse().unwrap_or(0)
    }

    /// Price of one dollar in the shop currency, or 0 when it is not set.
    pub fn usd_rate(&self) -> f64 {
        self.get("usd_rate").parse::<f64>().unwrap_or(0.0).max(0.0)
    }

    pub fn currency(&self) -> &str {
        self.get("currency")
    }

    pub fn money(&self, v: f64) -> String {
        money(v, self.currency())
    }

    /// The part every dashboard page needs. Never includes passwords, secrets or tokens.
    pub fn shared(&self) -> Value {
        json!({
            "shop_name": self.get("shop_name"),
            "currency": self.currency(),
            "usd_rate": self.usd_rate(),
            "store_enabled": self.get("store_enabled") == "1",
        })
    }

    /// Everything the settings page edits.
    pub fn editable(&self) -> Value {
        let mut out = serde_json::Map::new();
        for (key, _) in DEFAULTS {
            out.insert(key.to_string(), self.get(key).into());
        }
        Value::Object(out)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Location {
    pub id: i64,
    pub name: String,
}

pub async fn locations(c: &mut MySqlConnection) -> Result<Vec<Location>> {
    sqlx::query("SELECT id, name FROM locations ORDER BY id").all(c).await
}

pub fn location_name(locs: &[Location], id: i64) -> Option<&str> {
    locs.iter().find(|l| l.id == id).map(|l| l.name.as_str())
}

pub async fn set(c: &mut MySqlConnection, name: &str, value: &str) -> Result<()> {
    sqlx::query("REPLACE INTO settings (`name`, `value`) VALUES (?, ?)").bind(name).bind(value).run(c).await?;
    Ok(())
}

/// Writes several settings in one statement: either all of them are stored or none.
pub async fn set_many(c: &mut MySqlConnection, pairs: &[(&str, String)]) -> Result<()> {
    if pairs.is_empty() {
        return Ok(());
    }
    let sql = format!("REPLACE INTO settings (`name`, `value`) VALUES {}", vec!["(?, ?)"; pairs.len()].join(", "));
    let mut q = sqlx::query(&sql);
    for (name, value) in pairs {
        q = q.bind(*name).bind(value.as_str());
    }
    q.run(c).await?;
    Ok(())
}

/// The key that signs sessions and forms. Created on first use.
pub async fn app_secret(c: &mut MySqlConnection) -> Result<String> {
    let current: Option<String> = sqlx::query("SELECT `value` FROM settings WHERE `name` = 'app_secret'").scalar(c).await?;
    match current {
        Some(s) if s.len() >= 32 => Ok(s),
        _ => {
            let secret = random_hex(32);
            set(c, "app_secret", &secret).await?;
            Ok(secret)
        }
    }
}

/// WhatsApp number in international form (digits only), or empty.
fn normalize_whatsapp(raw: &str) -> Result<String> {
    let digits: String = crate::util::latin_digits(raw).chars().filter(char::is_ascii_digit).collect();
    let wa = digits.strip_prefix("00").unwrap_or(&digits);
    if wa.is_empty() {
        return Ok(String::new());
    }
    if wa.starts_with('0') {
        bail_user!("اكتب رقم واتساب بالصيغة الدولية بدون 0 في البداية — مثال: 963933123456");
    }
    if !(8..=15).contains(&wa.len()) {
        bail_user!("رقم واتساب غير صحيح — اكتبه بالصيغة الدولية مثل 963933123456");
    }
    Ok(wa.to_owned())
}

/// The bare Instagram account name (no @, no link), or empty.
fn normalize_instagram(raw: &str) -> Result<String> {
    let re = regex::Regex::new(r"(?i)^(https?://)?(www\.)?instagram\.com/").expect("valid pattern");
    let name = re.replace(raw.trim(), "").into_owned();
    let name = name.split('?').next().unwrap_or("").trim_matches([' ', '/', '@', '\t']).to_owned();
    let valid = name.len() <= 30 && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '_');
    if !valid {
        bail_user!("اسم حساب إنستغرام غير صحيح — مثال: aromenza");
    }
    Ok(name)
}

pub async fn save(c: &mut MySqlConnection, input: &Input) -> Result<()> {
    // Checked before anything is written, so a mistake saves nothing.
    let whatsapp = normalize_whatsapp(&input.str("store_whatsapp"))?;
    let instagram = normalize_instagram(&input.str("store_instagram"))?;

    let mut pairs: Vec<(&str, String)> = Vec::new();
    let name = input.cut("shop_name", 60);
    pairs.push(("shop_name", if name.is_empty() { "AROMENZA".into() } else { name }));
    for (key, len) in [
        ("currency", 10),
        ("shop_phone", 40),
        ("shop_address", 120),
        ("invoice_footer", 200),
        ("store_tagline", 120),
    ] {
        pairs.push((key, input.cut(key, len)));
    }
    for key in ["store_enabled", "store_hide_out"] {
        pairs.push((key, if input.flag(key) { "1" } else { "0" }.into()));
    }
    pairs.push(("store_whatsapp", whatsapp));
    pairs.push(("store_instagram", instagram));
    for (key, max) in [("return_days", 365), ("ship_days_min", 60), ("ship_days_max", 60)] {
        pairs.push((key, input.int(key).clamp(0, max).to_string()));
    }
    for key in ["ship_fee_min", "ship_fee_max"] {
        pairs.push((key, input.money_opt(key).map_or(String::new(), |v| v.to_string())));
    }

    let locs = locations(c).await?;
    let mut tx = c.begin().await?;
    set_many(&mut tx, &pairs).await?;
    for loc in locs {
        let name = input.cut(&format!("loc_{}", loc.id), 60);
        if !name.is_empty() {
            sqlx::query("UPDATE locations SET name = ? WHERE id = ?").bind(name).bind(loc.id).run(&mut tx).await?;
        }
    }
    tx.commit().await?;
    Ok(())
}

/// Saves the market price of the dollar, typed by hand, with the time of the change.
/// Returns the message to show.
pub async fn save_usd_rate(c: &mut MySqlConnection, settings: &Settings, raw: &str) -> Result<String> {
    let rate = round2(to_money(raw)).min(9_999_999.0);
    let value = if rate > 0.0 { rate.to_string() } else { String::new() };
    if value != settings.get("usd_rate") {
        let now: String = sqlx::query("SELECT CAST(NOW() AS CHAR)").scalar(c).await?.unwrap_or_default();
        let (at, src) = if value.is_empty() { (String::new(), String::new()) } else { (now, "سعر السوق — يدوي".into()) };
        set_many(c, &[("usd_rate", value), ("usd_rate_at", at), ("usd_rate_src", src)]).await?;
    }
    if rate <= 0.0 {
        return Ok("تم مسح سعر الدولار".into());
    }
    // Lines sold before their cost was known can be costed now.
    let note = crate::invoices::backfill_costs(c, rate).await?;
    Ok(format!("تم حفظ سعر الدولار: 1$ = {}{note}", number_format(rate, 2)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whatsapp_numbers() {
        assert_eq!(normalize_whatsapp("+90 554 011 71 33").unwrap(), "905540117133");
        assert_eq!(normalize_whatsapp("00963 933 123 456").unwrap(), "963933123456");
        assert_eq!(normalize_whatsapp("  ").unwrap(), "");
        assert!(normalize_whatsapp("0933123456").is_err());
        assert!(normalize_whatsapp("12345").is_err());
    }

    #[test]
    fn instagram_names() {
        assert_eq!(normalize_instagram("https://www.instagram.com/aromenza/?hl=ar").unwrap(), "aromenza");
        assert_eq!(normalize_instagram("@aromenza").unwrap(), "aromenza");
        assert!(normalize_instagram("not a name").is_err());
    }
}
