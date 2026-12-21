//! Products: reading them with their stock and cost, saving, archiving, categories and pictures.

use std::path::Path;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::{Connection, MySqlConnection};

use crate::bail_user;
use crate::db::Fetch;
use crate::error::{Error, Result};
use crate::images;
use crate::settings::{Settings, locations};
use crate::stock::{self, MAX_QTY, Move};
use crate::util::{Input, cut, n, none_if_empty, round2};

/// Gift occasions the shop can tag a product with. Customers filter the store by them.
pub const GIFT_OCCASIONS: [&str; 5] = ["عيد ميلاد", "عيد الأم", "تخرج", "زواج وخطوبة", "نجاح"];
pub const MAX_EXTRA_IMAGES: usize = 8;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Product {
    pub id: i64,
    pub name: String,
    pub code: Option<String>,
    pub category: Option<String>,
    pub brand: Option<String>,
    pub price: f64,
    /// Cost of one piece in the shop currency: `cost_usd` × today's rate, or the older local cost.
    pub cost: Option<f64>,
    pub cost_usd: Option<f64>,
    /// The older cost as stored, before the shop switched to dollars.
    #[serde(default)]
    pub cost_local: Option<f64>,
    pub min_qty: i64,
    pub image: Option<String>,
    pub description: Option<String>,
    pub occasions: Option<String>,
    pub is_public: bool,
    pub archived_at: Option<String>,
    pub featured_at: Option<String>,
    pub q1: i64,
    pub q2: i64,
    pub total: i64,
}

impl Product {
    fn with_cost(mut self, rate: f64) -> Self {
        self.cost_local = self.cost;
        if let Some(usd) = self.cost_usd {
            self.cost = (rate > 0.0).then(|| round2(usd * rate));
        }
        self
    }

    /// "ok", "low" (at or under the alert level) or "out".
    pub fn status(&self) -> &'static str {
        if self.total <= 0 {
            "out"
        } else if self.min_qty > 0 && self.total <= self.min_qty {
            "low"
        } else {
            "ok"
        }
    }

    pub fn occasion_list(&self) -> Vec<&'static str> {
        let own: Vec<&str> = self.occasions.as_deref().unwrap_or("").split(',').collect();
        GIFT_OCCASIONS.into_iter().filter(|o| own.contains(o)).collect()
    }
}

const SELECT: &str = "SELECT p.id, p.name, p.code, p.category, p.brand, p.price, p.cost, p.cost_usd, p.min_qty, p.image,
        p.description, p.occasions, p.is_public, p.archived_at, p.featured_at,
        COALESCE(s1.qty, 0) AS q1, COALESCE(s2.qty, 0) AS q2, COALESCE(s1.qty, 0) + COALESCE(s2.qty, 0) AS total
    FROM products p
    LEFT JOIN stock s1 ON s1.product_id = p.id AND s1.location_id = 1
    LEFT JOIN stock s2 ON s2.product_id = p.id AND s2.location_id = 2";

async fn select(c: &mut MySqlConnection, rate: f64, tail: &str) -> Result<Vec<Product>> {
    let rows: Vec<Product> = sqlx::query(&format!("{SELECT} {tail}")).all(c).await?;
    Ok(rows.into_iter().map(|p| p.with_cost(rate)).collect())
}

pub async fn active(c: &mut MySqlConnection, rate: f64) -> Result<Vec<Product>> {
    select(c, rate, "WHERE p.archived_at IS NULL ORDER BY p.name").await
}

pub async fn archived(c: &mut MySqlConnection, rate: f64) -> Result<Vec<Product>> {
    select(c, rate, "WHERE p.archived_at IS NOT NULL ORDER BY p.archived_at DESC, p.name").await
}

/// What customers may see: public products, in stock first, then "most popular", then newest.
pub async fn public(c: &mut MySqlConnection, settings: &Settings) -> Result<Vec<Product>> {
    let mut rows = select(
        c,
        settings.usd_rate(),
        "WHERE p.is_public = 1 AND p.archived_at IS NULL
         ORDER BY (COALESCE(s1.qty, 0) + COALESCE(s2.qty, 0) > 0) DESC, (p.featured_at IS NOT NULL) DESC, p.featured_at DESC, p.id DESC",
    )
    .await?;
    if settings.get("store_hide_out") == "1" {
        rows.retain(|p| p.total > 0);
    }
    Ok(rows)
}

pub async fn find(c: &mut MySqlConnection, id: i64, rate: f64) -> Result<Option<Product>> {
    let row: Option<Product> = sqlx::query(&format!("{SELECT} WHERE p.id = ?")).bind(id).opt(c).await?;
    Ok(row.map(|p| p.with_cost(rate)))
}

pub async fn get(c: &mut MySqlConnection, id: i64, rate: f64) -> Result<Product> {
    find(c, id, rate).await?.ok_or_else(|| Error::user("المنتج غير موجود"))
}

pub async fn archived_count(c: &mut MySqlConnection) -> Result<i64> {
    Ok(sqlx::query("SELECT COUNT(*) FROM products WHERE archived_at IS NOT NULL").scalar(c).await?.unwrap_or(0))
}

/// Hides a product from the store and every list. Its history stays, and it can be restored at any time.
/// The flag is false when it was archived already.
pub async fn archive(c: &mut MySqlConnection, id: i64) -> Result<(bool, String)> {
    let p = get(c, id, 0.0).await?;
    if p.archived_at.is_some() {
        return Ok((false, format!("«{}» مؤرشف مسبقاً", p.name)));
    }
    sqlx::query("UPDATE products SET archived_at = NOW() WHERE id = ?").bind(id).run(c).await?;
    let kept = if p.total > 0 { format!(" — رصيده ({}) محفوظ ويعود مع الاستعادة", n(p.total)) } else { String::new() };
    Ok((true, format!("أُرشف «{}»{kept}", p.name)))
}

pub async fn restore(c: &mut MySqlConnection, id: i64) -> Result<String> {
    let p = get(c, id, 0.0).await?;
    sqlx::query("UPDATE products SET archived_at = NULL WHERE id = ?").bind(id).run(c).await?;
    Ok(format!("استُعيد «{}» — عاد إلى المنتجات{}", p.name, if p.is_public { " وإلى المتجر" } else { "" }))
}

/// Marks a product as "most popular" so the store shows it first, or removes the mark.
pub async fn toggle_featured(c: &mut MySqlConnection, id: i64) -> Result<(bool, String)> {
    let p = get(c, id, 0.0).await?;
    let on = p.featured_at.is_none();
    let value = if on { "NOW()" } else { "NULL" };
    sqlx::query(&format!("UPDATE products SET featured_at = {value} WHERE id = ?")).bind(id).run(c).await?;
    Ok(if on {
        (true, format!("«{}» من الأكثر رواجاً — يظهر الآن في أوائل المتجر", p.name))
    } else {
        (false, format!("أُزيل «{}» من الأكثر رواجاً", p.name))
    })
}

/* ---------- Categories: text on the product, not a table of their own ---------- */

#[derive(Debug, Serialize, Deserialize)]
pub struct CategoryCount {
    pub name: String,
    pub n: i64,
}

pub async fn categories(c: &mut MySqlConnection) -> Result<Vec<CategoryCount>> {
    sqlx::query(
        "SELECT category AS name, COUNT(*) AS n FROM products
         WHERE category IS NOT NULL AND category <> '' GROUP BY category ORDER BY category",
    )
    .all(c)
    .await
}

/// Renames a category on all its products. Renaming to an existing one merges the two.
/// The flag is false when nothing changed.
pub async fn rename_category(c: &mut MySqlConnection, old: &str, new: &str) -> Result<(bool, String)> {
    let old = old.trim();
    let new = cut(new, 60);
    if old.is_empty() {
        bail_user!("الفئة غير موجودة");
    }
    if new.is_empty() {
        bail_user!("اكتب اسم الفئة — ولإزالتها من منتجاتها استخدم زر الحذف");
    }
    if new == old {
        return Ok((false, "لم يتغير اسم الفئة".into()));
    }

    let mut tx = c.begin().await?;
    let count: i64 =
        sqlx::query("SELECT COUNT(*) FROM products WHERE category = ? FOR UPDATE").bind(old).scalar(&mut tx).await?.unwrap_or(0);
    if count == 0 {
        bail_user!("الفئة «{old}» غير موجودة — ربما عُدّلت من جهاز آخر");
    }
    let other: i64 = sqlx::query("SELECT COUNT(*) FROM products WHERE category = ? AND category <> ? FOR UPDATE")
        .bind(&new)
        .bind(old)
        .scalar(&mut tx)
        .await?
        .unwrap_or(0);
    sqlx::query("UPDATE products SET category = ? WHERE category IN (?, ?)").bind(&new).bind(old).bind(&new).run(&mut tx).await?;
    tx.commit().await?;

    Ok((
        true,
        if other > 0 {
            format!("تم دمج «{old}» في فئة «{new}» — نُقل {} منتج", n(count))
        } else {
            format!("تم تغيير اسم الفئة إلى «{new}» في {} منتج", n(count))
        },
    ))
}

pub async fn delete_category(c: &mut MySqlConnection, name: &str) -> Result<String> {
    let name = name.trim();
    if name.is_empty() {
        bail_user!("الفئة غير موجودة");
    }
    let count = sqlx::query("UPDATE products SET category = NULL WHERE category = ?").bind(name).run(c).await?;
    if count == 0 {
        bail_user!("الفئة «{name}» غير موجودة — ربما عُدّلت من جهاز آخر");
    }
    Ok(format!("تم حذف الفئة «{name}» — أصبح {} منتج بدون فئة", n(count as i64)))
}

/* ---------- Pictures ---------- */

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtraImage {
    pub id: i64,
    pub file: String,
}

pub async fn extra_images(c: &mut MySqlConnection, product: i64) -> Result<Vec<ExtraImage>> {
    sqlx::query("SELECT id, file FROM product_images WHERE product_id = ? ORDER BY sort, id").bind(product).all(c).await
}

/// Every picture file of the product, the main one first.
pub async fn gallery(c: &mut MySqlConnection, p: &Product) -> Result<Vec<String>> {
    let mut files: Vec<String> = p.image.iter().cloned().collect();
    files.extend(extra_images(c, p.id).await?.into_iter().map(|i| i.file));
    Ok(files)
}

/* ---------- Saving ---------- */

/// Pictures sent with the product form, not yet decoded.
#[derive(Default)]
pub struct Uploads {
    pub main: Option<Vec<u8>>,
    pub extra: Vec<Vec<u8>>,
}

pub async fn save(c: &mut MySqlConnection, input: &Input, uploads: Uploads, dir: &Path) -> Result<i64> {
    let id = input.id("id");
    let name = input.cut("name", 150);
    let code = none_if_empty(input.cut("code", 60));
    if name.is_empty() {
        bail_user!("اسم المنتج مطلوب");
    }

    let current = match id {
        Some(id) => Some(get(c, id, 0.0).await?),
        None => None,
    };
    let duplicate = || Error::user(format!("الكود «{}» مستخدم لمنتج آخر", code.as_deref().unwrap_or("")));
    if let Some(code) = &code {
        let taken: Option<i64> =
            sqlx::query("SELECT id FROM products WHERE code = ? AND id <> ?").bind(code).bind(id.unwrap_or(0)).scalar(c).await?;
        if taken.is_some() {
            return Err(duplicate());
        }
    }

    let old_extra = match id {
        Some(id) => extra_images(c, id).await?,
        None => Vec::new(),
    };
    let remove = input.ints("remove_images");
    let (removed, kept): (Vec<_>, Vec<_>) = old_extra.into_iter().partition(|i| remove.contains(&i.id));
    if kept.len() + uploads.extra.len() > MAX_EXTRA_IMAGES {
        bail_user!("الحد {MAX_EXTRA_IMAGES} صور إضافية للمنتج — احذف بعض الصور أولاً");
    }

    // Pictures first: when one of them is not valid nothing is saved.
    let mut written = Vec::new();
    let new_main = store_pictures(uploads.main.into_iter().collect(), dir, &mut written).await?.pop();
    let new_extra = store_pictures(uploads.extra, dir, &mut written).await?;

    let old_main = current.as_ref().and_then(|p| p.image.clone());
    let main = new_main.or_else(|| if input.flag("remove_image") { None } else { old_main.clone() });

    let row = ProductRow { name, code: code.clone(), main, new_extra, kept, input, current: current.as_ref() };
    let (id, main) = match write_row(c, row, &removed).await {
        Ok(saved) => saved,
        Err(e) => {
            images::delete_all(dir, &written);
            return Err(if e.is_duplicate_key() { duplicate() } else { e });
        }
    };

    // Files that no row points to any more.
    let in_use: Vec<String> = extra_images(c, id).await?.into_iter().map(|i| i.file).collect();
    let orphans: Vec<String> = old_main
        .into_iter()
        .chain(removed.into_iter().map(|i| i.file))
        .filter(|f| Some(f) != main.as_ref() && !in_use.contains(f))
        .collect();
    images::delete_all(dir, &orphans);
    Ok(id)
}

async fn store_pictures(files: Vec<Vec<u8>>, dir: &Path, written: &mut Vec<String>) -> Result<Vec<String>> {
    let mut names = Vec::new();
    for bytes in files {
        let target = dir.to_owned();
        match tokio::task::spawn_blocking(move || images::store(&bytes, &target)).await? {
            Ok(name) => {
                written.push(name.clone());
                names.push(name);
            }
            Err(e) => {
                images::delete_all(dir, written);
                return Err(e);
            }
        }
    }
    Ok(names)
}

struct ProductRow<'a> {
    name: String,
    code: Option<String>,
    main: Option<String>,
    new_extra: Vec<String>,
    kept: Vec<ExtraImage>,
    input: &'a Input,
    current: Option<&'a Product>,
}

/// Writes the product and its picture rows in one transaction. Returns its id and final main picture.
async fn write_row(c: &mut MySqlConnection, row: ProductRow<'_>, removed: &[ExtraImage]) -> Result<(i64, Option<String>)> {
    let ProductRow { name, code, mut main, new_extra, kept, input, current } = row;
    let occasions: Vec<&str> = {
        let chosen = input.strings("occasions");
        GIFT_OCCASIONS.into_iter().filter(|o| chosen.iter().any(|c| c == o)).collect()
    };
    let cost_usd = input.money_opt("cost_usd");
    // The older local cost stays only until a dollar cost is entered.
    let cost = if cost_usd.is_none() { current.and_then(|p| p.cost_local) } else { None };
    let featured = input.flag("featured");
    let featured_since = current.and_then(|p| p.featured_at.clone()).filter(|_| featured);
    let locs = locations(c).await?;

    let mut tx = c.begin().await?;
    let fields = "name = ?, code = ?, category = ?, brand = ?, price = ?, cost = ?, cost_usd = ?, min_qty = ?, image = ?,
        description = ?, occasions = ?, is_public = ?, featured_at = IF(?, COALESCE(?, NOW()), NULL)";
    let sql = match current {
        Some(_) => format!("UPDATE products SET {fields} WHERE id = ?"),
        None => format!("INSERT INTO products SET {fields}"),
    };
    let mut q = sqlx::query(&sql)
        .bind(name)
        .bind(code)
        .bind(none_if_empty(input.cut("category", 60)))
        .bind(none_if_empty(input.cut("brand", 80)))
        .bind(input.money("price"))
        .bind(cost)
        .bind(cost_usd)
        .bind(input.int("min_qty").clamp(0, MAX_QTY))
        .bind(main.clone())
        .bind(none_if_empty(input.cut("description", 1000)))
        .bind(none_if_empty(occasions.join(",")))
        .bind(input.flag("is_public"))
        .bind(featured)
        .bind(featured_since);
    if let Some(p) = current {
        q = q.bind(p.id);
    }
    let new_id = q.insert(&mut tx).await?;
    let id = current.map_or(new_id, |p| p.id);

    if current.is_none() {
        for loc in &locs {
            sqlx::query("INSERT INTO stock (product_id, location_id, qty) VALUES (?, ?, 0)").bind(id).bind(loc.id).run(&mut tx).await?;
            let opening = input.int(&format!("open_{}", loc.id)).min(MAX_QTY);
            if opening > 0 {
                let mv = Move { product: id, kind: "in", qty: opening, from: None, to: Some(loc.id), note: "رصيد افتتاحي", invoice: None };
                stock::apply(&mut tx, mv).await?;
            }
        }
    }

    for img in removed {
        sqlx::query("DELETE FROM product_images WHERE id = ? AND product_id = ?").bind(img.id).bind(id).run(&mut tx).await?;
    }
    let mut sort: i64 =
        sqlx::query("SELECT COALESCE(MAX(sort), 0) FROM product_images WHERE product_id = ?").bind(id).scalar(&mut tx).await?.unwrap_or(0);
    for file in new_extra {
        sort += 1;
        sqlx::query("INSERT INTO product_images (product_id, file, sort) VALUES (?, ?, ?)").bind(id).bind(file).bind(sort).run(&mut tx).await?;
    }

    // "Make it the main one": the chosen extra picture and the main picture trade places.
    if let Some(chosen) = input.id("main_image").and_then(|m| kept.iter().find(|i| i.id == m)) {
        match &main {
            Some(old) => sqlx::query("UPDATE product_images SET file = ? WHERE id = ?").bind(old).bind(chosen.id).run(&mut tx).await?,
            None => sqlx::query("DELETE FROM product_images WHERE id = ?").bind(chosen.id).run(&mut tx).await?,
        };
        main = Some(chosen.file.clone());
    }
    // A product with extra pictures but no main one: the first of them becomes the main picture.
    if main.is_none()
        && let Some(first) = extra_images(&mut tx, id).await?.into_iter().next()
    {
        sqlx::query("DELETE FROM product_images WHERE id = ?").bind(first.id).run(&mut tx).await?;
        main = Some(first.file);
    }
    sqlx::query("UPDATE products SET image = ? WHERE id = ?").bind(main.clone()).bind(id).run(&mut tx).await?;
    tx.commit().await?;
    Ok((id, main))
}

/// Deletes a product for good, with its stock, movements, reviews and pictures. Old invoices keep its name.
pub async fn delete(c: &mut MySqlConnection, id: i64, dir: &Path) -> Result<Product> {
    let p = get(c, id, 0.0).await?;
    let files = gallery(c, &p).await?;
    sqlx::query("DELETE FROM products WHERE id = ?").bind(id).run(c).await?;
    images::delete_all(dir, &files);
    Ok(p)
}

/* ---------- Costs recorded in the local currency, before the switch to dollars ---------- */

pub async fn legacy_cost_count(c: &mut MySqlConnection) -> Result<i64> {
    Ok(sqlx::query("SELECT COUNT(*) FROM products WHERE cost IS NOT NULL AND cost_usd IS NULL").scalar(c).await?.unwrap_or(0))
}

pub async fn convert_legacy_costs(c: &mut MySqlConnection, rate: f64) -> Result<u64> {
    if rate <= 0.0 {
        bail_user!("حدد سعر صرف الدولار أولاً");
    }
    sqlx::query("UPDATE products SET cost_usd = ROUND(cost / ?, 2), cost = NULL WHERE cost IS NOT NULL AND cost_usd IS NULL")
        .bind(rate)
        .run(c)
        .await
}

/// The short form that the movement dialog, the quick search and the invoice form work with.
pub fn brief(p: &Product) -> Value {
    serde_json::json!({
        "id": p.id, "name": p.name, "code": p.code, "category": p.category, "price": p.price, "cost": p.cost,
        "image": images::url(p.image.as_deref(), true), "q1": p.q1, "q2": p.q2, "total": p.total, "status": p.status(),
    })
}
