//! Copies the data of the Lava shop into this shop's own, empty database. The source is only read.
//!
//!     aromenza import <source database> <folder with its product pictures>
//!
//! Left out on purpose: the shipping tokens of the old shop (they would log it out), the signing key, and the
//! settings that carry the Lava brand (name, WhatsApp, Instagram, slogan).

use std::path::Path;

use anyhow::{Context, ensure};
use sqlx::{Connection, MySqlPool};

use crate::config::is_identifier;
use crate::db::Fetch;
use crate::images;

/// (table, columns). Parents come before the tables that point to them.
const TABLES: [(&str, &str); 9] = [
    ("locations", "id, name"),
    (
        "products",
        "id, name, code, category, brand, price, cost, cost_usd, min_qty, image, description, occasions, is_public, archived_at, featured_at, created_at",
    ),
    ("stock", "product_id, location_id, qty"),
    ("product_images", "id, product_id, file, sort, created_at"),
    ("invoices", "id, location_id, customer, phone, subtotal, discount, total, usd_rate, note, status, created_at, cancelled_at"),
    ("invoice_items", "id, invoice_id, product_id, product_name, product_code, qty, price, cost, cost_usd, total"),
    ("movements", "id, product_id, type, from_loc, to_loc, qty, note, invoice_id, created_at"),
    ("expenses", "id, spent_on, category, amount, amount_usd, usd_rate, location_id, note, created_at"),
    ("reviews", "id, product_id, name, rating, comment, status, ip_hash, created_at, approved_at"),
];

const SETTINGS: &str = "'admin_password', 'currency', 'shop_phone', 'shop_address', 'store_hide_out', 'usd_rate',
    'usd_rate_at', 'usd_rate_src', 'return_days', 'ship_days_min', 'ship_days_max', 'ship_fee_min', 'ship_fee_max'";

pub async fn run(pool: &MySqlPool, own: &str, source: &str, pictures: &Path, uploads: &Path) -> anyhow::Result<()> {
    ensure!(is_identifier(source), "the source database name is not valid");
    ensure!(source != own, "the source is this shop's own database");
    let mut c = pool.acquire().await?;
    let count = |r: crate::error::Result<Option<i64>>| r.map(Option::unwrap_or_default).map_err(|e| anyhow::anyhow!("{e}"));
    for table in ["products", "invoices", "movements", "expenses"] {
        let rows = count(sqlx::query(&format!("SELECT COUNT(*) FROM `{table}`")).scalar(&mut c).await)?;
        ensure!(rows == 0, "`{table}` in {own} already has {rows} rows: importing is only possible into an empty shop");
    }

    let mut tx = c.begin().await?;
    for (table, columns) in TABLES {
        let list = columns.split(", ").map(|n| format!("`{n}`")).collect::<Vec<_>>().join(", ");
        // The two locations exist already: take over their names.
        let verb = if table == "locations" { "REPLACE" } else { "INSERT" };
        let done = sqlx::query(&format!("{verb} INTO `{table}` ({list}) SELECT {list} FROM `{source}`.`{table}`"))
            .execute(&mut *tx)
            .await
            .with_context(|| format!("copying {table}"))?;
        println!("{table:<16} {}", done.rows_affected());
    }
    sqlx::query(&format!(
        "REPLACE INTO settings (`name`, `value`) SELECT `name`, `value` FROM `{source}`.settings WHERE `name` IN ({SETTINGS})"
    ))
    .execute(&mut *tx)
    .await
    .context("copying settings")?;

    // Nothing is kept unless every sum matches.
    for (what, sql) in [
        ("stock", "SELECT CAST(COALESCE(SUM(qty), 0) AS SIGNED) FROM `{db}`.stock"),
        ("invoice totals", "SELECT CAST(COALESCE(SUM(total), 0) * 100 AS SIGNED) FROM `{db}`.invoices"),
        ("invoice lines", "SELECT CAST(COALESCE(SUM(total), 0) * 100 AS SIGNED) FROM `{db}`.invoice_items"),
        ("movements", "SELECT CAST(COALESCE(SUM(qty), 0) AS SIGNED) FROM `{db}`.movements"),
    ] {
        let theirs = count(sqlx::query(&sql.replace("{db}", source)).scalar(&mut tx).await)?;
        let ours = count(sqlx::query(&sql.replace("{db}", own)).scalar(&mut tx).await)?;
        ensure!(theirs == ours, "{what} do not match after copying ({theirs} there, {ours} here): nothing was imported");
    }

    let files: Vec<String> = sqlx::query("SELECT image FROM products WHERE image IS NOT NULL UNION SELECT file FROM product_images")
        .column(&mut tx)
        .await
        .map_err(|e| anyhow::anyhow!("{e}"))?;
    std::fs::create_dir_all(uploads)?;
    let mut missing = 0;
    for file in files.iter().filter(|f| images::valid_name(f)) {
        for name in [file.clone(), images::thumb_name(file)] {
            if std::fs::copy(pictures.join(&name), uploads.join(&name)).is_err() {
                missing += 1;
            }
        }
    }
    tx.commit().await?;
    println!("pictures         {} products or extra pictures, {missing} files not found in {}", files.len(), pictures.display());
    println!("Import finished. The Lava database was not changed.");
    Ok(())
}
