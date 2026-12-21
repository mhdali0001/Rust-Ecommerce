//! Expenses (rent, salaries, electricity…). Typed in the shop currency or in dollars, and taken off
//! the profit in the monthly report.

use serde::{Deserialize, Serialize};
use sqlx::MySqlConnection;

use crate::bail_user;
use crate::db::Fetch;
use crate::error::{Error, Result};
use crate::settings::{location_name, locations};
use crate::stock::date;
use crate::util::{Input, none_if_empty, round2};

/// Suggested kinds. The ones used before are offered too.
const SUGGESTED: [&str; 10] = [
    "إيجار", "رواتب", "كهرباء وماء", "إنترنت واتصالات", "نقل وتوصيل", "تسويق وإعلانات", "صيانة", "مواد تغليف", "ضرائب ورسوم", "أخرى",
];

#[derive(Debug, Serialize, Deserialize)]
pub struct Expense {
    pub id: i64,
    pub spent_on: String,
    pub category: String,
    /// Always in the shop currency.
    pub amount: f64,
    pub amount_usd: Option<f64>,
    pub usd_rate: Option<f64>,
    pub location_id: Option<i64>,
    pub note: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CategoryTotal {
    pub name: String,
    pub total: f64,
}

pub async fn find(c: &mut MySqlConnection, id: i64) -> Result<Option<Expense>> {
    sqlx::query("SELECT * FROM expenses WHERE id = ?").bind(id).opt(c).await
}

/// Expenses of [from, to), newest first.
pub async fn list(c: &mut MySqlConnection, from: &str, to: &str, category: &str) -> Result<Vec<Expense>> {
    sqlx::query(
        "SELECT * FROM expenses WHERE spent_on >= ? AND spent_on < ? AND (? = '' OR category = ?) ORDER BY spent_on DESC, id DESC",
    )
    .bind(from)
    .bind(to)
    .bind(category)
    .bind(category)
    .all(c)
    .await
}

pub async fn by_category(c: &mut MySqlConnection, from: &str, to: &str) -> Result<Vec<CategoryTotal>> {
    sqlx::query(
        "SELECT category AS name, SUM(amount) AS total FROM expenses WHERE spent_on >= ? AND spent_on < ? GROUP BY category ORDER BY total DESC",
    )
    .bind(from)
    .bind(to)
    .all(c)
    .await
}

pub async fn total(c: &mut MySqlConnection, from: &str, to: &str) -> Result<f64> {
    Ok(sqlx::query("SELECT COALESCE(SUM(amount), 0) FROM expenses WHERE spent_on >= ? AND spent_on < ?")
        .bind(from)
        .bind(to)
        .scalar(c)
        .await?
        .unwrap_or(0.0))
}

pub async fn categories(c: &mut MySqlConnection) -> Result<Vec<String>> {
    let mut all: Vec<String> = SUGGESTED.iter().map(|s| s.to_string()).collect();
    for used in sqlx::query("SELECT DISTINCT category FROM expenses ORDER BY category").column::<String>(c).await? {
        if !all.contains(&used) {
            all.push(used);
        }
    }
    Ok(all)
}

/// Adds or edits an expense. A dollar amount is converted at today's rate, and the rate is kept with it.
/// Editing without changing the dollar amount keeps the original rate, so old expenses keep their value.
pub async fn save(c: &mut MySqlConnection, input: &Input, rate_now: f64) -> Result<()> {
    let id = input.id("id");
    let old = match id {
        Some(id) => Some(find(c, id).await?.ok_or_else(|| Error::user("المصروف غير موجود"))?),
        None => None,
    };
    let Some(day) = date(&input.str("spent_on")) else { bail_user!("اختر تاريخاً صحيحاً") };
    let category = input.cut("category", 60);
    if category.is_empty() {
        bail_user!("اختر نوع المصروف");
    }
    let typed = input.money("amount");
    if typed <= 0.0 {
        bail_user!("أدخل مبلغ المصروف");
    }

    let (amount, usd, rate) = if input.str("currency") == "usd" {
        let original = old.as_ref().filter(|o| o.amount_usd == Some(typed)).and_then(|o| o.usd_rate).filter(|r| *r > 0.0);
        let rate = original.unwrap_or(rate_now);
        if rate <= 0.0 {
            bail_user!("حدد سعر صرف الدولار من الإعدادات أولاً، أو أدخل المبلغ بالليرة");
        }
        (round2(typed * rate), Some(typed), Some(rate))
    } else {
        (typed, None, None)
    };

    let locs = locations(c).await?;
    let location = input.id("location_id").filter(|l| location_name(&locs, *l).is_some());
    let fields = "spent_on = ?, category = ?, amount = ?, amount_usd = ?, usd_rate = ?, location_id = ?, note = ?";
    let sql = match id {
        Some(_) => format!("UPDATE expenses SET {fields} WHERE id = ?"),
        None => format!("INSERT INTO expenses SET {fields}"),
    };
    let q = sqlx::query(&sql)
        .bind(day)
        .bind(category)
        .bind(amount)
        .bind(usd)
        .bind(rate)
        .bind(location)
        .bind(none_if_empty(input.cut("note", 255)));
    match id {
        Some(id) => q.bind(id).run(c).await?,
        None => q.run(c).await?,
    };
    Ok(())
}

pub async fn delete(c: &mut MySqlConnection, id: i64) -> Result<()> {
    if sqlx::query("DELETE FROM expenses WHERE id = ?").bind(id).run(c).await? == 0 {
        bail_user!("المصروف غير موجود — ربما حُذف من جهاز آخر");
    }
    Ok(())
}
