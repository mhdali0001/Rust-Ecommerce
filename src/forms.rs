//! The two forms on the contact page: a message, and a wholesale appointment. Each one becomes an email.

use lettre::message::Mailbox;
use lettre::message::header::ContentType;
use lettre::transport::smtp::authentication::Credentials;
use lettre::{AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor};
use serde_json::Value;

use crate::config::FormsConfig;
use crate::error::Result;
use crate::util::Input;

/// People need longer than this to fill in a form; bots do not.
const MIN_FILL_MS: i64 = 3000;

/// (field, label in the email, longest value, required)
type Field = (&'static str, &'static str, usize, bool);

const MESSAGE: [Field; 4] = [
    ("name", "Ad Soyad", 120, true),
    ("contact", "E-posta veya telefon", 160, true),
    ("subject", "Konu", 80, true),
    ("body", "Mesaj", 3000, true),
];
const APPOINTMENT: [Field; 7] = [
    ("name", "Ad Soyad", 120, true),
    ("company", "Firma", 160, true),
    ("city", "Şehir", 80, true),
    ("phone", "Telefon", 30, true),
    ("when", "Tercih edilen tarih", 40, true),
    ("catalogs", "Kataloglar", 1600, false),
    ("note", "Not", 1000, false),
];

#[derive(Debug, PartialEq)]
pub enum Outcome {
    Sent,
    Disabled,
    Spam,
    Invalid,
}

pub fn is_phone(s: &str) -> bool {
    let s = s.trim();
    let digits = s.chars().filter(char::is_ascii_digit).count();
    let body = s.strip_prefix('+').unwrap_or(s);
    (7..=20).contains(&body.len()) && digits >= 7 && body.chars().all(|c| c.is_ascii_digit() || " ()-".contains(c))
}

pub fn is_email(s: &str) -> bool {
    s.trim().parse::<lettre::Address>().is_ok_and(|a| a.domain().contains('.'))
}

/// The filled-in fields as (label, value), or `None` when something is missing or not valid.
fn read(kind: &str, input: &Input) -> Option<Vec<(&'static str, String)>> {
    if !input.flag("consent") {
        return None;
    }
    let fields: &[Field] = if kind == "appointment" { &APPOINTMENT } else { &MESSAGE };
    let mut lines = Vec::new();
    for (key, label, max, required) in fields {
        let value = match input.0.get(key) {
            Some(Value::Array(_)) => input.strings(key).join(", "),
            _ => input.str(key).trim().to_owned(),
        };
        if value.chars().count() > *max || (*required && value.is_empty()) {
            return None;
        }
        let valid = match *key {
            "phone" => is_phone(&value),
            "contact" => is_phone(&value) || is_email(&value),
            _ => true,
        };
        if !valid {
            return None;
        }
        if !value.is_empty() {
            lines.push((*label, value));
        }
    }
    Some(lines)
}

pub async fn submit(cfg: &FormsConfig, kind: &str, input: &Input) -> Result<Outcome> {
    if !cfg.enabled {
        return Ok(Outcome::Disabled);
    }
    if !input.str("website").trim().is_empty() {
        return Ok(Outcome::Sent); // A hidden field only bots fill in: answer as if it worked, send nothing.
    }
    let Some(lines) = read(kind, input) else { return Ok(Outcome::Invalid) };
    if input.int("elapsed") < MIN_FILL_MS {
        return Ok(Outcome::Spam);
    }
    send(cfg, kind, input, &lines).await?;
    Ok(Outcome::Sent)
}

async fn send(cfg: &FormsConfig, kind: &str, input: &Input, lines: &[(&str, String)]) -> Result<()> {
    let (to, title) = if kind == "appointment" {
        (&cfg.appointment_to, "Toptan randevu talebi")
    } else {
        (&cfg.message_to, "Web sitesi mesajı")
    };
    // Header values must stay on one line.
    let name = input.str("name").split_whitespace().collect::<Vec<_>>().join(" ");
    let mut mail = Message::builder()
        .from(Mailbox::new(Some("AROMENZA".into()), cfg.mail_from.parse()?))
        .to(to.parse()?)
        .subject(format!("{title} · {name}"))
        .header(ContentType::TEXT_PLAIN);
    if let Ok(address) = input.str("contact").trim().parse() {
        mail = mail.reply_to(Mailbox::new(None, address));
    }
    let body = lines.iter().map(|(label, value)| format!("{label}: {value}")).collect::<Vec<_>>().join("\n");

    if cfg.smtp_host.is_empty() {
        return Err(anyhow::anyhow!("FORMS_ENABLED is on but SMTP_HOST is empty").into());
    }
    let mut smtp = if cfg.smtp_port == 465 {
        AsyncSmtpTransport::<Tokio1Executor>::relay(&cfg.smtp_host)?
    } else {
        AsyncSmtpTransport::<Tokio1Executor>::starttls_relay(&cfg.smtp_host)?
    }
    .port(cfg.smtp_port);
    if !cfg.smtp_user.is_empty() {
        smtp = smtp.credentials(Credentials::new(cfg.smtp_user.clone(), cfg.smtp_pass.clone()));
    }
    smtp.build().send(mail.body(body)?).await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn message() -> Value {
        json!({ "name": "Ayşe", "contact": "ayse@example.com", "subject": "Ürün", "body": "Merhaba", "consent": true, "website": "", "elapsed": 9000 })
    }

    #[test]
    fn contact_details() {
        assert!(is_phone("+90 554 011 71 33"));
        assert!(!is_phone("12345"));
        assert!(!is_phone("555-CALL-NOW"));
        assert!(is_email("a@example.com"));
        assert!(!is_email("a@example"));
    }

    #[test]
    fn required_fields() {
        assert_eq!(read("message", &Input(message())).unwrap().len(), 4);
        for key in ["name", "contact", "subject", "body", "consent"] {
            let mut v = message();
            v[key] = json!("");
            assert!(read("message", &Input(v)).is_none(), "{key} must be required");
        }
    }

    #[test]
    fn appointment_lists_the_chosen_catalogs() {
        let v = json!({ "name": "A", "company": "B", "city": "C", "phone": "0554 011 71 33", "when": "2026-12-30", "catalogs": ["Oud", "Misk"], "consent": true });
        let lines = read("appointment", &Input(v)).unwrap();
        assert!(lines.contains(&("Kataloglar", "Oud, Misk".to_owned())));
    }
}
