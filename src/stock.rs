//! Stock movements. The stock rows of a product are locked before they change, so two devices
//! can never sell the same piece.

use serde::{Deserialize, Serialize};
use sqlx::{Connection, MySqlConnection};

use crate::bail_user;
use crate::db::Fetch;
use crate::error::{Error, Result};
use crate::settings::{location_name, locations};
use crate::util::{Input, cut, none_if_empty};

pub const MAX_QTY: i64 = 1_000_000;
/// How long a movement or quick sale can be undone. Later mistakes are fixed with a count.
pub const UNDO_MINUTES: i64 = 15;

pub fn kind_label(kind: &str) -> &'static str {
    match kind {
        "in" => "إدخال",
        "out" => "إخراج",
        "transfer" => "نقل",
        "adjust" => "جرد",
        _ => "",
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Move<'a> {
    pub product: i64,
    /// in, out, transfer or adjust.
    pub kind: &'a str,
    /// For `adjust`: the counted quantity, not the difference.
    pub qty: i64,
    pub from: Option<i64>,
    pub to: Option<i64>,
    pub note: &'a str,
    pub invoice: Option<i64>,
}

#[derive(Debug)]
pub struct Moved {
    pub message: String,
    /// `None` when a count matched the stock and nothing was recorded.
    pub id: Option<i64>,
}

/// Locks the stock rows of a product until the transaction ends. Returns (location, quantity) pairs.
pub async fn lock(c: &mut MySqlConnection, product: i64) -> Result<Vec<(i64, i64)>> {
    #[derive(Deserialize)]
    struct Row {
        location_id: i64,
        qty: i64,
    }
    let rows: Vec<Row> = sqlx::query("SELECT location_id, qty FROM stock WHERE product_id = ? ORDER BY location_id FOR UPDATE")
        .bind(product)
        .all(c)
        .await?;
    Ok(rows.into_iter().map(|r| (r.location_id, r.qty)).collect())
}

pub fn at(have: &[(i64, i64)], location: i64) -> i64 {
    have.iter().find(|(l, _)| *l == location).map_or(0, |(_, q)| *q)
}

async fn add(c: &mut MySqlConnection, product: i64, location: i64, delta: i64) -> Result<()> {
    sqlx::query("INSERT INTO stock (product_id, location_id, qty) VALUES (?, ?, ?) ON DUPLICATE KEY UPDATE qty = qty + ?")
        .bind(product)
        .bind(location)
        .bind(delta)
        .bind(delta)
        .run(c)
        .await?;
    Ok(())
}

/// Records one movement in its own transaction.
pub async fn record(c: &mut MySqlConnection, mv: Move<'_>) -> Result<Moved> {
    let mut tx = c.begin().await?;
    let moved = apply(&mut tx, mv).await?;
    tx.commit().await?;
    Ok(moved)
}

/// Changes the stock and writes the movement. Must run inside a transaction.
pub async fn apply(c: &mut MySqlConnection, mv: Move<'_>) -> Result<Moved> {
    let locs = locations(c).await?;
    let name: String = sqlx::query("SELECT name FROM products WHERE id = ?")
        .bind(mv.product)
        .scalar(c)
        .await?
        .ok_or_else(|| Error::user("اختر منتجاً"))?;
    let qty = mv.qty;
    if qty > MAX_QTY {
        bail_user!("الكمية كبيرة جداً");
    }
    if mv.kind != "adjust" && qty < 1 {
        bail_user!("أدخل كمية صحيحة (1 أو أكثر)");
    }

    let have = lock(c, mv.product).await?;
    let place = |loc: Option<i64>| -> Result<(i64, String)> {
        loc.and_then(|id| location_name(&locs, id).map(|n| (id, n.to_owned()))).ok_or_else(|| Error::user("اختر المقر"))
    };
    let enough = |(id, place): &(i64, String)| -> Result<()> {
        let h = at(&have, *id);
        if qty > h {
            bail_user!("الكمية غير كافية في {place} — المتوفر {h} فقط");
        }
        Ok(())
    };

    let (from, to, recorded, message) = match mv.kind {
        "in" => {
            let to = place(mv.to)?;
            add(c, mv.product, to.0, qty).await?;
            (None, Some(to.0), qty, format!("تم إدخال {qty} من «{name}» إلى {}", to.1))
        }
        "out" => {
            let from = place(mv.from)?;
            enough(&from)?;
            add(c, mv.product, from.0, -qty).await?;
            (Some(from.0), None, qty, format!("تم إخراج {qty} من «{name}» من {}", from.1))
        }
        "transfer" => {
            let (from, to) = (place(mv.from)?, place(mv.to)?);
            if from.0 == to.0 {
                bail_user!("اختر مقرين مختلفين للنقل");
            }
            enough(&from)?;
            add(c, mv.product, from.0, -qty).await?;
            add(c, mv.product, to.0, qty).await?;
            (Some(from.0), Some(to.0), qty, format!("تم نقل {qty} من «{name}» من {} إلى {}", from.1, to.1))
        }
        "adjust" => {
            if qty < 0 {
                bail_user!("الكمية لا يمكن أن تكون سالبة");
            }
            let to = place(mv.to)?;
            let diff = qty - at(&have, to.0);
            if diff == 0 {
                return Ok(Moved { message: format!("الكمية مطابقة في {} — لا يوجد فرق", to.1), id: None });
            }
            add(c, mv.product, to.0, diff).await?;
            (None, Some(to.0), diff, format!("تم تصحيح رصيد «{name}» في {} إلى {qty} ({diff:+})", to.1))
        }
        _ => bail_user!("نوع الحركة غير صحيح"),
    };

    let id = sqlx::query("INSERT INTO movements (product_id, type, from_loc, to_loc, qty, note, invoice_id) VALUES (?, ?, ?, ?, ?, ?, ?)")
        .bind(mv.product)
        .bind(mv.kind)
        .bind(from)
        .bind(to)
        .bind(recorded)
        .bind(none_if_empty(cut(mv.note, 255)))
        .bind(mv.invoice)
        .insert(c)
        .await?;
    Ok(Moved { message, id: Some(id) })
}

/// Reverses a recent movement and removes it, as if it never happened. Only the latest movement
/// of a product, and never one that belongs to an invoice.
pub async fn undo(c: &mut MySqlConnection, id: i64) -> Result<String> {
    #[derive(Deserialize)]
    struct Row {
        product_id: i64,
        kind: String,
        from_loc: Option<i64>,
        to_loc: Option<i64>,
        qty: i64,
        invoice_id: Option<i64>,
        fresh: i64,
        name: String,
    }
    let mut tx = c.begin().await?;
    let m: Row = sqlx::query(
        "SELECT m.product_id, m.type AS kind, m.from_loc, m.to_loc, m.qty, m.invoice_id, p.name,
                IF(m.created_at >= NOW() - INTERVAL ? MINUTE, 1, 0) AS fresh
         FROM movements m JOIN products p ON p.id = m.product_id WHERE m.id = ? FOR UPDATE",
    )
    .bind(UNDO_MINUTES)
    .bind(id)
    .opt(&mut tx)
    .await?
    .ok_or_else(|| Error::user("الحركة غير موجودة — ربما تم التراجع عنها مسبقاً"))?;
    if m.invoice_id.is_some() {
        bail_user!("هذه الحركة جزء من فاتورة — ألغِ الفاتورة بدلاً من ذلك");
    }
    if m.fresh == 0 {
        bail_user!("مضى أكثر من {UNDO_MINUTES} دقيقة على الحركة — صحّح الرصيد بحركة جرد");
    }

    let have = lock(&mut tx, m.product_id).await?;
    let newer: Option<i64> =
        sqlx::query("SELECT id FROM movements WHERE product_id = ? AND id > ? LIMIT 1").bind(m.product_id).bind(id).scalar(&mut tx).await?;
    if newer.is_some() {
        bail_user!("سُجّلت حركة أحدث على هذا المنتج — صحّح الرصيد بحركة جرد");
    }

    if let Some(to) = m.to_loc {
        if at(&have, to) < m.qty {
            bail_user!("لا يمكن التراجع — الرصيد الحالي أقل من كمية الحركة");
        }
        add(&mut tx, m.product_id, to, -m.qty).await?;
    }
    if let Some(from) = m.from_loc {
        add(&mut tx, m.product_id, from, m.qty).await?;
    }
    sqlx::query("DELETE FROM movements WHERE id = ?").bind(id).run(&mut tx).await?;
    tx.commit().await?;
    Ok(format!("تم التراجع عن {} «{}» — عاد الرصيد كما كان", kind_label(&m.kind), m.name))
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Movement {
    pub id: i64,
    pub product_id: i64,
    #[serde(rename = "type")]
    pub kind: String,
    pub from_loc: Option<i64>,
    pub to_loc: Option<i64>,
    pub qty: i64,
    pub note: Option<String>,
    pub invoice_id: Option<i64>,
    pub created_at: String,
    pub product_name: String,
    pub product_code: Option<String>,
}

/// The movement log, newest first. Filters: product_id, type, loc, q, from, to.
pub async fn list(c: &mut MySqlConnection, f: &Input, limit: i64) -> Result<Vec<Movement>> {
    let mut wheres: Vec<&str> = Vec::new();
    let mut args: Vec<String> = Vec::new();
    if let Some(id) = f.id("product_id") {
        wheres.push("m.product_id = ?");
        args.push(id.to_string());
    }
    let kind = f.str("type");
    if !kind_label(&kind).is_empty() {
        wheres.push("m.type = ?");
        args.push(kind);
    }
    if let Some(loc) = f.id("loc") {
        wheres.push("(m.from_loc = ? OR m.to_loc = ?)");
        args.extend([loc.to_string(), loc.to_string()]);
    }
    let q = f.str("q").trim().to_owned();
    if !q.is_empty() {
        let like = like(&q);
        args.extend([like.clone(), like.clone(), like]);
        match q.trim_start_matches('#').parse::<i64>() {
            Ok(invoice) => {
                wheres.push("(p.name LIKE ? OR p.code LIKE ? OR m.note LIKE ? OR m.invoice_id = ?)");
                args.push(invoice.to_string());
            }
            Err(_) => wheres.push("(p.name LIKE ? OR p.code LIKE ? OR m.note LIKE ?)"),
        }
    }
    if let Some(d) = date(&f.str("from")) {
        wheres.push("m.created_at >= ?");
        args.push(d);
    }
    if let Some(d) = date(&f.str("to")) {
        wheres.push("m.created_at < ? + INTERVAL 1 DAY");
        args.push(d);
    }

    let filter = if wheres.is_empty() { String::new() } else { format!("WHERE {}", wheres.join(" AND ")) };
    let sql = format!(
        "SELECT m.id, m.product_id, m.type, m.from_loc, m.to_loc, m.qty, m.note, m.invoice_id, m.created_at,
                p.name AS product_name, p.code AS product_code
         FROM movements m JOIN products p ON p.id = m.product_id {filter} ORDER BY m.id DESC LIMIT {limit}"
    );
    args.into_iter().fold(sqlx::query(&sql), |q, a| q.bind(a)).all(c).await
}

/// A LIKE pattern that matches the text anywhere, taking % and _ literally.
pub fn like(q: &str) -> String {
    format!("%{}%", q.replace('\\', "\\\\").replace('%', "\\%").replace('_', "\\_"))
}

/// The value when it is a real YYYY-MM-DD date.
pub fn date(s: &str) -> Option<String> {
    chrono::NaiveDate::parse_from_str(s.trim(), "%Y-%m-%d").ok().map(|d| d.format("%Y-%m-%d").to_string())
}
