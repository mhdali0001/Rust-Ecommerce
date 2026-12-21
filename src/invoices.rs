//! Sales invoices. An invoice and the stock it takes out are written in one transaction:
//! either all of it is saved or nothing is.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::{Connection, MySqlConnection};

use crate::bail_user;
use crate::db::Fetch;
use crate::error::{Error, Result};
use crate::products::{self, Product};
use crate::settings::{location_name, locations};
use crate::stock::{self, MAX_QTY, Move, UNDO_MINUTES};
use crate::util::{Input, n, none_if_empty, round2};

const MAX_LINES: usize = 200;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Invoice {
    pub id: i64,
    pub location_id: i64,
    pub customer: Option<String>,
    pub phone: Option<String>,
    pub subtotal: f64,
    pub discount: f64,
    pub total: f64,
    pub usd_rate: Option<f64>,
    pub note: Option<String>,
    pub status: String,
    pub created_at: String,
    pub cancelled_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InvoiceItem {
    pub id: i64,
    pub product_id: Option<i64>,
    pub product_name: String,
    pub product_code: Option<String>,
    pub qty: i64,
    pub price: f64,
    pub cost: Option<f64>,
    pub cost_usd: Option<f64>,
    pub total: f64,
}

/// An invoice in the list, with its number of pieces and its profit.
#[derive(Debug, Serialize, Deserialize)]
pub struct InvoiceRow {
    #[serde(flatten)]
    pub invoice: Invoice,
    pub pieces: i64,
    pub profit: Option<f64>,
    pub cost_missing: i64,
    pub cost_known: i64,
    #[serde(default)]
    pub profit_state: String,
}

/// "full": every line has a known cost. "partial": some do, so the profit is approximate. "none": no line does.
pub fn profit_state(known: i64, missing: i64) -> &'static str {
    match (known, missing) {
        (_, 0) => "full",
        (0, _) => "none",
        _ => "partial",
    }
}

#[derive(Debug, Clone, Default)]
pub struct Meta {
    pub customer: String,
    pub phone: String,
    pub discount: f64,
    pub note: String,
}

impl Meta {
    pub fn from_input(i: &Input) -> Self {
        Self { customer: i.cut("customer", 100), phone: i.cut("phone", 30), discount: i.money("discount"), note: i.cut("note", 255) }
    }
}

pub struct Line {
    pub product: Product,
    pub qty: i64,
    pub price: f64,
    pub total: f64,
}

/// An invoice that was checked and summed but not written yet.
pub struct Prepared {
    pub location: i64,
    pub lines: Vec<Line>,
    pub subtotal: f64,
    pub discount: f64,
    pub total: f64,
    pub meta: Meta,
    rate: f64,
}

/// Checks the lines and computes the totals without writing anything.
/// A line without a price uses the product's own price.
pub async fn prepare(c: &mut MySqlConnection, location: i64, lines: &[Value], meta: Meta, rate: f64) -> Result<Prepared> {
    if location_name(&locations(c).await?, location).is_none() {
        bail_user!("اختر المقر الذي تُباع منه البضاعة");
    }
    if lines.is_empty() {
        bail_user!("أضف منتجاً واحداً على الأقل إلى الفاتورة");
    }
    if lines.len() > MAX_LINES {
        bail_user!("عدد بنود الفاتورة كبير جداً");
    }
    let mut prepared = Vec::with_capacity(lines.len());
    for line in lines {
        let line = Input(line.clone());
        let product = products::find(c, line.int("product_id"), rate)
            .await?
            .ok_or_else(|| Error::user("أحد منتجات الفاتورة غير موجود"))?;
        let qty = line.int("qty");
        if qty < 1 {
            bail_user!("أدخل كمية صحيحة لـ «{}»", product.name);
        }
        if qty > MAX_QTY {
            bail_user!("الكمية كبيرة جداً");
        }
        let price = line.money_opt("price").unwrap_or(product.price);
        prepared.push(Line { total: round2(qty as f64 * price), product, qty, price });
    }
    let subtotal = round2(prepared.iter().map(|l| l.total).sum());
    let discount = meta.discount.min(subtotal);
    Ok(Prepared { location, lines: prepared, subtotal, discount, total: round2(subtotal - discount), meta, rate })
}

/// Makes sure every quantity is available. With `lock` the stock stays locked until the transaction ends.
pub async fn check_stock(c: &mut MySqlConnection, p: &Prepared, lock: bool) -> Result<()> {
    let mut need: BTreeMap<i64, (i64, &str)> = BTreeMap::new();
    for line in &p.lines {
        need.entry(line.product.id).or_insert((0, &line.product.name)).0 += line.qty;
    }
    for (product, (qty, name)) in need {
        let have = if lock {
            stock::at(&stock::lock(c, product).await?, p.location)
        } else {
            sqlx::query("SELECT qty FROM stock WHERE product_id = ? AND location_id = ?")
                .bind(product)
                .bind(p.location)
                .scalar(c)
                .await?
                .unwrap_or(0)
        };
        if qty > have {
            let locs = locations(c).await?;
            bail_user!("الكمية غير كافية من «{name}» في {} — المتوفر {have} فقط", location_name(&locs, p.location).unwrap_or("المقر"));
        }
    }
    Ok(())
}

/// Writes a prepared invoice and takes its quantities out of stock. Must run inside a transaction.
pub async fn insert(c: &mut MySqlConnection, p: &Prepared) -> Result<i64> {
    // Checked first, so a refused sale never uses up an invoice number.
    check_stock(c, p, true).await?;

    let id = sqlx::query(
        "INSERT INTO invoices (location_id, customer, phone, subtotal, discount, total, usd_rate, note) VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(p.location)
    .bind(none_if_empty(p.meta.customer.clone()))
    .bind(none_if_empty(p.meta.phone.clone()))
    .bind(p.subtotal)
    .bind(p.discount)
    .bind(p.total)
    .bind((p.rate > 0.0).then_some(p.rate))
    .bind(none_if_empty(p.meta.note.clone()))
    .insert(c)
    .await?;

    // Name, code and cost are copied into the line, so later changes to the product never change this invoice.
    for l in &p.lines {
        sqlx::query(
            "INSERT INTO invoice_items (invoice_id, product_id, product_name, product_code, qty, price, cost, cost_usd, total)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(id)
        .bind(l.product.id)
        .bind(&l.product.name)
        .bind(&l.product.code)
        .bind(l.qty)
        .bind(l.price)
        .bind(l.product.cost)
        .bind(l.product.cost_usd)
        .bind(l.total)
        .run(c)
        .await?;
    }

    // Always in product order, so two invoices saved at once cannot block each other.
    let mut order: Vec<&Line> = p.lines.iter().collect();
    order.sort_by_key(|l| l.product.id);
    for l in order {
        let note = &p.meta.customer;
        stock::apply(c, Move { product: l.product.id, kind: "out", qty: l.qty, from: Some(p.location), to: None, note, invoice: Some(id) })
            .await?;
    }
    Ok(id)
}

pub async fn create(c: &mut MySqlConnection, location: i64, lines: &[Value], meta: Meta, rate: f64) -> Result<i64> {
    let prepared = prepare(c, location, lines, meta, rate).await?;
    let mut tx = c.begin().await?;
    let id = insert(&mut tx, &prepared).await?;
    tx.commit().await?;
    Ok(id)
}

/// Marks the invoice as cancelled and returns its quantities to the same location. It stays in the log,
/// so invoice numbers have no gaps.
pub async fn cancel(c: &mut MySqlConnection, id: i64) -> Result<()> {
    let mut tx = c.begin().await?;
    let inv: Invoice = sqlx::query("SELECT * FROM invoices WHERE id = ? FOR UPDATE")
        .bind(id)
        .opt(&mut tx)
        .await?
        .ok_or_else(|| Error::user("الفاتورة غير موجودة"))?;
    if inv.status == "cancelled" {
        bail_user!("الفاتورة ملغاة مسبقاً");
    }
    let mut lines = items(&mut tx, id).await?;
    lines.sort_by_key(|l| l.product_id);
    for l in lines {
        // A deleted product has no stock to return to.
        let Some(product) = l.product_id else { continue };
        let mv = Move { product, kind: "in", qty: l.qty, from: None, to: Some(inv.location_id), note: "إلغاء فاتورة", invoice: Some(id) };
        stock::apply(&mut tx, mv).await?;
    }
    sqlx::query("UPDATE invoices SET status = 'cancelled', cancelled_at = NOW() WHERE id = ?").bind(id).run(&mut tx).await?;
    tx.commit().await?;
    Ok(())
}

/// Fails unless the invoice was made a moment ago, for the "undo" button of a quick sale.
pub async fn check_undo(c: &mut MySqlConnection, id: i64) -> Result<()> {
    let fresh: Option<i64> = sqlx::query("SELECT IF(created_at >= NOW() - INTERVAL ? MINUTE, 1, 0) FROM invoices WHERE id = ?")
        .bind(UNDO_MINUTES)
        .bind(id)
        .scalar(c)
        .await?;
    match fresh {
        None => bail_user!("الفاتورة غير موجودة"),
        Some(0) => bail_user!("مضى وقت طويل على البيع — ألغِ الفاتورة من صفحتها إن لزم"),
        Some(_) => Ok(()),
    }
}

pub async fn find(c: &mut MySqlConnection, id: i64) -> Result<Option<Invoice>> {
    sqlx::query("SELECT * FROM invoices WHERE id = ?").bind(id).opt(c).await
}

pub async fn items(c: &mut MySqlConnection, id: i64) -> Result<Vec<InvoiceItem>> {
    sqlx::query("SELECT * FROM invoice_items WHERE invoice_id = ? ORDER BY id").bind(id).all(c).await
}

/// The invoice list, newest first. Filters: q, loc, status, from, to.
pub async fn list(c: &mut MySqlConnection, f: &Input, limit: i64) -> Result<Vec<InvoiceRow>> {
    let mut wheres: Vec<&str> = Vec::new();
    let mut args: Vec<String> = Vec::new();
    let q = f.str("q").trim().trim_start_matches('#').to_owned();
    if !q.is_empty() {
        let like = stock::like(&q);
        if let Ok(id) = q.parse::<i64>() {
            wheres.push("(i.id = ? OR i.customer LIKE ? OR i.phone LIKE ?)");
            args.extend([id.to_string(), like.clone(), like]);
        } else {
            wheres.push(
                "(i.customer LIKE ? OR i.phone LIKE ?
                  OR EXISTS (SELECT 1 FROM invoice_items x WHERE x.invoice_id = i.id AND x.product_name LIKE ?))",
            );
            args.extend([like.clone(), like.clone(), like]);
        }
    }
    if let Some(loc) = f.id("loc") {
        wheres.push("i.location_id = ?");
        args.push(loc.to_string());
    }
    let status = f.str("status");
    if ["paid", "cancelled"].contains(&status.as_str()) {
        wheres.push("i.status = ?");
        args.push(status);
    }
    if let Some(d) = stock::date(&f.str("from")) {
        wheres.push("i.created_at >= ?");
        args.push(d);
    }
    if let Some(d) = stock::date(&f.str("to")) {
        wheres.push("i.created_at < ? + INTERVAL 1 DAY");
        args.push(d);
    }

    let filter = if wheres.is_empty() { String::new() } else { format!("WHERE {}", wheres.join(" AND ")) };
    let sql = format!(
        "SELECT i.*,
            (SELECT COALESCE(SUM(qty), 0) FROM invoice_items x WHERE x.invoice_id = i.id) AS pieces,
            (SELECT SUM(x.total - x.qty * x.cost) FROM invoice_items x WHERE x.invoice_id = i.id) - i.discount AS profit,
            (SELECT COUNT(*) FROM invoice_items x WHERE x.invoice_id = i.id AND x.cost IS NULL) AS cost_missing,
            (SELECT COUNT(*) FROM invoice_items x WHERE x.invoice_id = i.id AND x.cost IS NOT NULL) AS cost_known
         FROM invoices i {filter} ORDER BY i.id DESC LIMIT {limit}"
    );
    let mut rows: Vec<InvoiceRow> = args.into_iter().fold(sqlx::query(&sql), |q, a| q.bind(a)).all(c).await?;
    for r in &mut rows {
        r.profit_state = profit_state(r.cost_known, r.cost_missing).to_owned();
    }
    Ok(rows)
}

/* ---------- Lines sold before their cost was known ---------- */

const PENDING: &str = "FROM invoice_items x JOIN products p ON p.id = x.product_id
    WHERE x.cost IS NULL AND ((p.cost_usd IS NOT NULL AND ? > 0) OR (p.cost_usd IS NULL AND p.cost IS NOT NULL))";

/// (lines, invoices) whose cost can be worked out now.
pub async fn pending_costs(c: &mut MySqlConnection, rate: f64) -> Result<(i64, i64)> {
    #[derive(Deserialize)]
    struct Row {
        lines: i64,
        invoices: i64,
    }
    let r: Row = sqlx::query(&format!("SELECT COUNT(*) AS `lines`, COUNT(DISTINCT x.invoice_id) AS invoices {PENDING}")).bind(rate).one(c).await?;
    Ok((r.lines, r.invoices))
}

/// Fills in the missing costs with today's cost of each product. Lines that already have a cost never change.
/// Returns the text to add to the message, or an empty string when nothing was missing.
pub async fn backfill_costs(c: &mut MySqlConnection, rate: f64) -> Result<String> {
    #[derive(Deserialize)]
    struct Row {
        id: i64,
        invoice_id: i64,
        cost_local: Option<f64>,
        cost_usd: Option<f64>,
    }
    let rows: Vec<Row> = sqlx::query(&format!("SELECT x.id, x.invoice_id, p.cost AS cost_local, p.cost_usd {PENDING}")).bind(rate).all(c).await?;
    if rows.is_empty() {
        return Ok(String::new());
    }
    let mut invoices: Vec<i64> = rows.iter().map(|r| r.invoice_id).collect();
    invoices.sort_unstable();
    invoices.dedup();

    let mut tx = c.begin().await?;
    for r in &rows {
        let cost = r.cost_usd.map(|usd| round2(usd * rate)).or(r.cost_local);
        sqlx::query("UPDATE invoice_items SET cost = ?, cost_usd = ? WHERE id = ? AND cost IS NULL")
            .bind(cost)
            .bind(r.cost_usd)
            .bind(r.id)
            .run(&mut tx)
            .await?;
        if r.cost_usd.is_some() {
            sqlx::query("UPDATE invoices SET usd_rate = ? WHERE id = ? AND usd_rate IS NULL").bind(rate).bind(r.invoice_id).run(&mut tx).await?;
        }
    }
    tx.commit().await?;
    Ok(format!(" — وحُسبت تكلفة {} بند في {} فاتورة كانت بلا تكلفة، بسعر الصرف الحالي", n(rows.len() as i64), n(invoices.len() as i64)))
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn profit_states() {
        assert_eq!(profit_state(3, 0), "full");
        assert_eq!(profit_state(0, 0), "full");
        assert_eq!(profit_state(1, 2), "partial");
        assert_eq!(profit_state(0, 2), "none");
    }
}
