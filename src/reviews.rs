//! Customer reviews. They are sent from the product page and stay hidden until the shop approves them.
//!
//! Against spam: a hidden field only bots fill in, a signed timestamp that refuses instant submissions,
//! and a limit per device. The visitor's address itself is never stored, only a keyed hash of it.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::MySqlConnection;

use crate::bail_user;
use crate::db::Fetch;
use crate::error::Result;
use crate::util::{Input, cut, hmac_hex, none_if_empty, same, unix_now};

const MIN_SECONDS: i64 = 4;
const MAX_AGE: i64 = 86_400;
const MAX_PER_HOUR: i64 = 3;

#[derive(Debug, Serialize, Deserialize)]
pub struct Review {
    pub id: i64,
    pub name: String,
    pub rating: i64,
    pub comment: Option<String>,
    pub created_at: String,
    pub approved_at: Option<String>,
}

#[derive(Debug, Clone, Copy, Default, Serialize)]
pub struct Rating {
    pub avg: f64,
    pub n: i64,
}

fn signature(secret: &str, product: i64, t: i64) -> String {
    hmac_hex(secret, &format!("review|{product}|{t}"))
}

/// Proof that the form came from this product's page, and when.
pub fn token(secret: &str, product: i64) -> Value {
    let t = unix_now();
    json!({ "t": t, "sig": signature(secret, product, t) })
}

/// The messages are keys that the store translates into the visitor's language.
pub async fn submit(c: &mut MySqlConnection, secret: &str, product: i64, ip: &str, input: &Input) -> Result<()> {
    if !input.str("website").trim().is_empty() {
        return Ok(()); // A bot: answer as if it worked, so it does not learn that it was caught.
    }
    let t = input.int("t");
    let age = unix_now() - t;
    if !same(&signature(secret, product, t), &input.str("sig")) || age > MAX_AGE {
        bail_user!("expired");
    }
    if age < MIN_SECONDS {
        bail_user!("too_fast");
    }
    let rating = input.int("rating");
    if !(1..=5).contains(&rating) {
        bail_user!("rating");
    }
    let name = input.cut("name", 60);
    if name.chars().count() < 2 {
        bail_user!("name");
    }
    let comment = cut(&input.str("comment").replace("\r\n", "\n").replace('\r', "\n"), 1000);
    let text = format!("{comment} {name}").to_lowercase();
    if ["http://", "https://", "www."].iter().any(|l| text.contains(l)) {
        bail_user!("links");
    }

    let device = hmac_hex(secret, ip)[..16].to_owned();
    let recent: i64 = sqlx::query("SELECT COUNT(*) FROM reviews WHERE ip_hash = ? AND created_at > NOW() - INTERVAL 1 HOUR")
        .bind(&device)
        .scalar(c)
        .await?
        .unwrap_or(0);
    if recent >= MAX_PER_HOUR {
        bail_user!("too_many");
    }
    let today: i64 = sqlx::query("SELECT COUNT(*) FROM reviews WHERE ip_hash = ? AND product_id = ? AND created_at > NOW() - INTERVAL 1 DAY")
        .bind(&device)
        .bind(product)
        .scalar(c)
        .await?
        .unwrap_or(0);
    if today > 0 {
        bail_user!("already");
    }
    sqlx::query("INSERT INTO reviews (product_id, name, rating, comment, ip_hash) VALUES (?, ?, ?, ?, ?)")
        .bind(product)
        .bind(name)
        .bind(rating)
        .bind(none_if_empty(comment))
        .bind(device)
        .run(c)
        .await?;
    Ok(())
}

/// Average and number of published reviews for every product that has any.
pub async fn ratings(c: &mut MySqlConnection) -> Result<HashMap<i64, Rating>> {
    #[derive(Deserialize)]
    struct Row {
        product_id: i64,
        avg: f64,
        n: i64,
    }
    let rows: Vec<Row> =
        sqlx::query("SELECT product_id, AVG(rating) AS avg, COUNT(*) AS n FROM reviews WHERE status = 'approved' GROUP BY product_id").all(c).await?;
    Ok(rows.into_iter().map(|r| (r.product_id, Rating { avg: (r.avg * 10.0).round() / 10.0, n: r.n })).collect())
}

pub async fn published(c: &mut MySqlConnection, product: i64) -> Result<Vec<Review>> {
    sqlx::query(
        "SELECT id, name, rating, comment, created_at, approved_at FROM reviews
         WHERE product_id = ? AND status = 'approved' ORDER BY approved_at DESC, id DESC LIMIT 50",
    )
    .bind(product)
    .all(c)
    .await
}

/* ---------- Dashboard ---------- */

#[derive(Debug, Serialize, Deserialize)]
pub struct AdminReview {
    #[serde(flatten)]
    pub review: Review,
    pub product_id: i64,
    pub product_name: String,
}

pub async fn count(c: &mut MySqlConnection, status: &str) -> Result<i64> {
    Ok(sqlx::query("SELECT COUNT(*) FROM reviews WHERE status = ?").bind(status).scalar(c).await?.unwrap_or(0))
}

pub async fn list(c: &mut MySqlConnection, status: &str) -> Result<Vec<AdminReview>> {
    sqlx::query(
        "SELECT r.id, r.name, r.rating, r.comment, r.created_at, r.approved_at, r.product_id, p.name AS product_name
         FROM reviews r JOIN products p ON p.id = r.product_id WHERE r.status = ? ORDER BY r.created_at DESC, r.id DESC LIMIT 300",
    )
    .bind(status)
    .all(c)
    .await
}

pub async fn set_published(c: &mut MySqlConnection, id: i64, published: bool) -> Result<()> {
    let (status, at) = if published { ("approved", "NOW()") } else { ("pending", "NULL") };
    let changed = sqlx::query(&format!("UPDATE reviews SET status = ?, approved_at = {at} WHERE id = ?")).bind(status).bind(id).run(c).await?;
    if changed == 0 {
        exists(c, id).await?;
    }
    Ok(())
}

async fn exists(c: &mut MySqlConnection, id: i64) -> Result<()> {
    if sqlx::query("SELECT id FROM reviews WHERE id = ?").bind(id).scalar::<i64>(c).await?.is_none() {
        bail_user!("التقييم غير موجود — ربما حُذف من جهاز آخر");
    }
    Ok(())
}

pub async fn publish_all(c: &mut MySqlConnection) -> Result<u64> {
    sqlx::query("UPDATE reviews SET status = 'approved', approved_at = NOW() WHERE status = 'pending'").run(c).await
}

pub async fn delete(c: &mut MySqlConnection, id: i64) -> Result<()> {
    exists(c, id).await?;
    sqlx::query("DELETE FROM reviews WHERE id = ?").bind(id).run(c).await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_token_only_fits_its_own_product() {
        let t = token("secret", 7);
        let sig = t["sig"].as_str().unwrap();
        let time = t["t"].as_i64().unwrap();
        assert!(same(&signature("secret", 7, time), sig));
        assert!(!same(&signature("secret", 8, time), sig));
        assert!(!same(&signature("secret", 7, time + 1), sig));
    }
}
