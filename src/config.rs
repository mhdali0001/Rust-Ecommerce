//! Settings read from the environment (.env locally). See .env.example for what each one does.

use std::env;

#[derive(Debug, Clone)]
pub struct Config {
    pub bind: String,
    pub trust_proxy: bool,
    pub site_url: String,
    pub db: DbConfig,
    pub forms: FormsConfig,
    pub umami_id: String,
    pub umami_domains: String,
    /// Address of a running `npm run dev`, to load the frontend from Vite instead of public/build.
    pub vite_dev_url: Option<String>,
}

#[derive(Debug, Clone)]
pub struct DbConfig {
    pub host: String,
    pub port: u16,
    pub name: String,
    pub user: String,
    pub pass: String,
    pub timezone: String,
}

#[derive(Debug, Clone)]
pub struct FormsConfig {
    pub enabled: bool,
    pub message_to: String,
    pub appointment_to: String,
    pub mail_from: String,
    pub smtp_host: String,
    pub smtp_port: u16,
    pub smtp_user: String,
    pub smtp_pass: String,
}


fn var(name: &str, default: &str) -> String {
    match env::var(name) {
        Ok(v) if !v.trim().is_empty() => v.trim().to_owned(),
        _ => default.to_owned(),
    }
}

fn flag(name: &str) -> bool {
    matches!(var(name, "").to_ascii_lowercase().as_str(), "1" | "true" | "yes" | "on")
}

impl Config {
    pub fn from_env() -> anyhow::Result<Self> {
        let db = DbConfig {
            host: var("DB_HOST", "127.0.0.1"),
            port: var("DB_PORT", "3306").parse()?,
            name: var("DB_NAME", "aromenza_store"),
            user: var("DB_USER", "root"),
            pass: env::var("DB_PASS").unwrap_or_default(),
            timezone: var("DB_TIMEZONE", "+03:00"),
        };
        anyhow::ensure!(is_identifier(&db.name), "DB_NAME may only contain letters, digits, _ and -");
        anyhow::ensure!(
            db.timezone.chars().all(|c| c.is_ascii_alphanumeric() || "+-:/_".contains(c)),
            "DB_TIMEZONE is not valid"
        );

        Ok(Self {
            bind: var("BIND", "127.0.0.1:8080"),
            trust_proxy: flag("TRUST_PROXY"),
            site_url: var("SITE_URL", "https://aromenza.com").trim_end_matches('/').to_owned(),
            db,
            forms: FormsConfig {
                enabled: flag("FORMS_ENABLED"),
                message_to: var("FORMS_MESSAGE_TO", "info@aromenza.com"),
                appointment_to: var("FORMS_APPOINTMENT_TO", "sales@aromenza.com"),
                mail_from: var("MAIL_FROM", "info@aromenza.com"),
                smtp_host: var("SMTP_HOST", ""),
                smtp_port: var("SMTP_PORT", "587").parse()?,
                smtp_user: var("SMTP_USER", ""),
                smtp_pass: env::var("SMTP_PASS").unwrap_or_default(),
            },
            umami_id: var("UMAMI_WEBSITE_ID", "0906e977-eb91-413a-8969-20c4ca661486"),
            umami_domains: var("UMAMI_DOMAINS", "aromenza.com"),
            vite_dev_url: env::var("VITE_DEV_URL").ok().filter(|v| !v.trim().is_empty()),
        })
    }
}

/// True for names that are safe to put between backticks in SQL.
pub fn is_identifier(name: &str) -> bool {
    !name.is_empty() && name.len() <= 64 && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}
