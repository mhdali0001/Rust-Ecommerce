//! Dashboard login with one password.
//!
//! The session is a signed cookie, so nothing is stored on the server. Its signature covers the current
//! password hash: changing the password logs every other device out. Forgot the password? Delete the
//! `admin_password` row from the settings table, and the dashboard asks for a new one.

use std::time::Duration;

use axum::http::HeaderMap;
use sqlx::MySqlConnection;

use crate::bail_user;
use crate::db::Fetch;
use crate::error::Result;
use crate::settings::set;
use crate::util::{hmac_hex, random_hex, same, unix_now};

const COOKIE: &str = "az_admin";
const DAY: i64 = 86_400;
const REMEMBER_DAYS: i64 = 30;
/// This many wrong passwords from one address…
const MAX_FAILS: i64 = 5;
/// …lock it out for this many minutes.
const LOCK_MINUTES: i64 = 15;

/// Accepts the hashes PHP writes ($2y$) as well as our own.
async fn verify(password: &str, hash: &str) -> bool {
    let (password, hash) = (password.to_owned(), hash.to_owned());
    tokio::task::spawn_blocking(move || bcrypt::verify(password, &hash).unwrap_or(false)).await.unwrap_or(false)
}

pub async fn password_hash(c: &mut MySqlConnection) -> Result<String> {
    Ok(sqlx::query("SELECT `value` FROM settings WHERE `name` = 'admin_password'").scalar(c).await?.unwrap_or_default())
}

#[derive(Debug, Clone, PartialEq)]
pub struct Session {
    /// Identifies this login, so its messages reach only its own browser.
    pub id: String,
    expires: i64,
    remember: bool,
}

impl Session {
    pub fn new(remember: bool) -> Self {
        Self { id: random_hex(12), expires: unix_now() + if remember { REMEMBER_DAYS * DAY } else { DAY }, remember }
    }

    fn payload(&self) -> String {
        format!("{}.{}.{}", self.id, self.expires, u8::from(self.remember))
    }

    fn sign(&self, secret: &str, hash: &str) -> String {
        hmac_hex(secret, &format!("admin|{}|{hash}", self.payload()))
    }

    /// The Set-Cookie value. Without "remember me" it ends with the browser session.
    pub fn cookie(&self, secret: &str, hash: &str, https: bool) -> String {
        let age = if self.remember { format!("; Max-Age={}", REMEMBER_DAYS * DAY) } else { String::new() };
        format!("{COOKIE}={}.{}; Path=/; HttpOnly; SameSite=Lax{age}{}", self.payload(), self.sign(secret, hash), secure(https))
    }

    pub fn read(headers: &HeaderMap, secret: &str, hash: &str) -> Option<Self> {
        if hash.is_empty() {
            return None;
        }
        let raw = cookie(headers, COOKIE)?;
        let (payload, signature) = raw.rsplit_once('.')?;
        let mut parts = payload.split('.');
        let session = Self { id: parts.next()?.to_owned(), expires: parts.next()?.parse().ok()?, remember: parts.next()? == "1" };
        (same(&session.sign(secret, hash), signature) && session.expires > unix_now()).then_some(session)
    }

    /// A session in use is extended once half of its time has passed. The id stays.
    pub fn renewed(&self) -> Option<Self> {
        let life = if self.remember { REMEMBER_DAYS * DAY } else { DAY };
        (self.expires - unix_now() < life / 2).then(|| Self { expires: unix_now() + life, ..self.clone() })
    }

    pub fn is_remembered(&self) -> bool {
        self.remember
    }
}

pub fn clear_cookie(https: bool) -> String {
    format!("{COOKIE}=; Path=/; HttpOnly; SameSite=Lax; Max-Age=0{}", secure(https))
}

fn secure(https: bool) -> &'static str {
    if https { "; Secure" } else { "" }
}

fn cookie<'a>(headers: &'a HeaderMap, name: &str) -> Option<&'a str> {
    headers
        .get_all("cookie")
        .iter()
        .filter_map(|v| v.to_str().ok())
        .flat_map(|v| v.split(';'))
        .find_map(|pair| pair.trim().strip_prefix(name)?.strip_prefix('='))
}

pub async fn login(c: &mut MySqlConnection, ip: &str, password: &str) -> Result<()> {
    sqlx::query("DELETE FROM login_attempts WHERE created_at < NOW() - INTERVAL 1 DAY").run(c).await?;
    if fails(c, ip).await? >= MAX_FAILS {
        let seconds: i64 = sqlx::query(
            "SELECT TIMESTAMPDIFF(SECOND, NOW(), MIN(created_at) + INTERVAL ? MINUTE) FROM login_attempts
             WHERE ip = ? AND created_at > NOW() - INTERVAL ? MINUTE",
        )
        .bind(LOCK_MINUTES)
        .bind(ip)
        .bind(LOCK_MINUTES)
        .scalar(c)
        .await?
        .unwrap_or(0);
        bail_user!("محاولات خاطئة كثيرة — حاول مرة أخرى بعد {} دقيقة", (seconds + 59).max(60) / 60);
    }

    // Counted before the password is checked, so many guesses sent at once cannot slip past the limit.
    let attempt = sqlx::query("INSERT INTO login_attempts (ip) VALUES (?)").bind(ip).insert(c).await?;
    let hash = password_hash(c).await?;
    if password.is_empty() || !verify(password, &hash).await {
        tokio::time::sleep(Duration::from_millis(400)).await;
        let left = MAX_FAILS - fails(c, ip).await?;
        let hint = if (1..=2).contains(&left) { format!(" — بقيت {left} محاولة") } else { String::new() };
        bail_user!("كلمة المرور غير صحيحة{hint}");
    }
    sqlx::query("DELETE FROM login_attempts WHERE ip = ? AND id <= ?").bind(ip).bind(attempt).run(c).await?;
    Ok(())
}

async fn fails(c: &mut MySqlConnection, ip: &str) -> Result<i64> {
    Ok(sqlx::query("SELECT COUNT(*) FROM login_attempts WHERE ip = ? AND created_at > NOW() - INTERVAL ? MINUTE")
        .bind(ip)
        .bind(LOCK_MINUTES)
        .scalar(c)
        .await?
        .unwrap_or(0))
}

/// Stores a new password and returns its hash.
pub async fn set_password(c: &mut MySqlConnection, new: &str, confirm: &str) -> Result<String> {
    if new.chars().count() < 8 {
        bail_user!("كلمة المرور قصيرة — 8 أحرف على الأقل");
    }
    if new.len() > 72 {
        bail_user!("كلمة المرور طويلة جداً");
    }
    if new != confirm {
        bail_user!("كلمتا المرور غير متطابقتين");
    }
    let new = new.to_owned();
    let hash = tokio::task::spawn_blocking(move || bcrypt::hash(new, bcrypt::DEFAULT_COST)).await??;
    set(c, "admin_password", &hash).await?;
    Ok(hash)
}

pub async fn change_password(c: &mut MySqlConnection, current: &str, new: &str, confirm: &str) -> Result<String> {
    if !verify(current, &password_hash(c).await?).await {
        tokio::time::sleep(Duration::from_millis(400)).await;
        bail_user!("كلمة المرور الحالية غير صحيحة");
    }
    set_password(c, new, confirm).await
}

#[cfg(test)]
mod tests {
    use super::*;

    fn headers(set_cookie: &str) -> HeaderMap {
        let mut h = HeaderMap::new();
        h.insert("cookie", format!("other=1; {}", set_cookie.split(';').next().unwrap()).parse().unwrap());
        h
    }

    #[test]
    fn a_session_is_tied_to_the_secret_and_the_password() {
        let s = Session::new(true);
        let h = headers(&s.cookie("secret", "hash", true));
        assert_eq!(Session::read(&h, "secret", "hash"), Some(s));
        assert_eq!(Session::read(&h, "secret", "new hash"), None, "a new password ends old sessions");
        assert_eq!(Session::read(&h, "other", "hash"), None);
        assert_eq!(Session::read(&h, "secret", ""), None, "no password set yet");
        assert_eq!(Session::read(&HeaderMap::new(), "secret", "hash"), None);
    }

    #[test]
    fn expired_or_edited_cookies_are_refused() {
        let old = Session { id: "a".into(), expires: unix_now() - 1, remember: false };
        assert_eq!(Session::read(&headers(&old.cookie("s", "h", false)), "s", "h"), None);
        let cookie = Session::new(false).cookie("s", "h", false).replace(".0.", ".1.");
        assert_eq!(Session::read(&headers(&cookie), "s", "h"), None);
    }

    #[tokio::test]
    async fn php_password_hashes_work() {
        // password_hash('secret123', PASSWORD_BCRYPT) has the $2y$ prefix; the algorithm is the same as $2b$.
        let hash = bcrypt::hash("secret123", 4).unwrap().replacen("$2b$", "$2y$", 1);
        assert!(verify("secret123", &hash).await);
        assert!(!verify("secret124", &hash).await);
    }
}
