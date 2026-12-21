//! Sales figures for the dashboard and the monthly profit report.
//!
//! Profit = Σ(line total − quantity × cost) − invoice discounts. A line sold before its cost was known
//! has no profit; the month is then marked "partial" or "none" instead of showing a wrong number.
//! Net = profit − expenses.

use std::cmp::Ordering;
use std::collections::{BTreeMap, HashMap};

use chrono::{Datelike, Months, NaiveDate};
use serde::{Deserialize, Serialize};
use sqlx::MySqlConnection;

use crate::db::{self, Fetch};
use crate::error::Result;
use crate::invoices::profit_state;
use crate::util::round2;

/// Month names as used in Syria and the Levant.
const MONTHS: [&str; 12] = [
    "كانون الثاني", "شباط", "آذار", "نيسان", "أيار", "حزيران", "تموز", "آب", "أيلول", "تشرين الأول", "تشرين الثاني", "كانون الأول",
];

/// "2026-11" → «تشرين الثاني 2026»
pub fn month_name(ym: &str) -> String {
    let (y, m) = ym.split_once('-').unwrap_or((ym, "1"));
    let m: usize = m.parse().unwrap_or(1);
    format!("{} {y}", MONTHS[(m.clamp(1, 12)) - 1])
}

#[derive(Debug, Serialize)]
pub struct Period {
    pub total: f64,
    pub count: i64,
    pub profit: f64,
    pub profit_state: &'static str,
    pub pieces: i64,
}

#[derive(Debug, Serialize)]
pub struct Sales {
    pub today: Period,
    pub month: Period,
}

/// Paid sales of today and of this month.
pub async fn sales(c: &mut MySqlConnection) -> Result<Sales> {
    Ok(Sales { today: period(c, "CURDATE()").await?, month: period(c, "DATE_FORMAT(CURDATE(), '%Y-%m-01')").await? })
}

async fn period(c: &mut MySqlConnection, since: &str) -> Result<Period> {
    #[derive(Deserialize)]
    struct Head {
        total: f64,
        count: i64,
        discount: f64,
    }
    #[derive(Deserialize)]
    struct Lines {
        pieces: i64,
        gross: f64,
        missing: i64,
        known: i64,
    }
    let h: Head = sqlx::query(&format!(
        "SELECT COALESCE(SUM(total), 0) AS total, COUNT(*) AS `count`, COALESCE(SUM(discount), 0) AS discount
         FROM invoices WHERE status = 'paid' AND created_at >= {since}"
    ))
    .one(c)
    .await?;
    let l: Lines = sqlx::query(&format!(
        "SELECT COALESCE(SUM(x.qty), 0) AS pieces, COALESCE(SUM(x.total - x.qty * x.cost), 0) AS gross,
                COALESCE(SUM(x.cost IS NULL), 0) AS missing, COALESCE(SUM(x.cost IS NOT NULL), 0) AS known
         FROM invoice_items x JOIN invoices i ON i.id = x.invoice_id
         WHERE i.status = 'paid' AND i.created_at >= {since}"
    ))
    .one(c)
    .await?;
    Ok(Period {
        total: h.total,
        count: h.count,
        profit: round2(l.gross - h.discount),
        profit_state: profit_state(l.known, l.missing),
        pieces: l.pieces,
    })
}

/// Paid sales per day for the last `days` days, including days without sales.
pub async fn sales_by_day(c: &mut MySqlConnection, days: i64) -> Result<Vec<DaySales>> {
    let rows: Vec<DaySales> = sqlx::query(
        "SELECT CAST(DATE(created_at) AS CHAR) AS day, SUM(total) AS total, COUNT(*) AS n FROM invoices
         WHERE status = 'paid' AND created_at >= CURDATE() - INTERVAL ? DAY GROUP BY day",
    )
    .bind(days - 1)
    .all(c)
    .await?;
    let mut out = Vec::new();
    for offset in (0..days).rev() {
        let day = db::day(c, -offset).await?;
        let row = rows.iter().find(|r| r.day == day);
        out.push(DaySales { total: row.map_or(0.0, |r| r.total), n: row.map_or(0, |r| r.n), day });
    }
    Ok(out)
}

#[derive(Debug, Serialize, Deserialize)]
pub struct DaySales {
    pub day: String,
    pub total: f64,
    pub n: i64,
}

/* ---------- The report ---------- */

#[derive(Debug, Serialize)]
pub struct Range {
    pub key: String,
    pub label: String,
    /// First day, included.
    pub from: String,
    /// Last day, not included.
    pub to: String,
    pub prev_from: String,
    pub prev_to: String,
}

/// Years that have invoices, newest first.
pub async fn years(c: &mut MySqlConnection) -> Result<Vec<i32>> {
    let now = today(c).await?.year();
    let first: Option<i32> = sqlx::query("SELECT YEAR(MIN(created_at)) FROM invoices").scalar(c).await?;
    Ok((first.unwrap_or(now).min(now)..=now).rev().collect())
}

async fn today(c: &mut MySqlConnection) -> Result<NaiveDate> {
    Ok(db::day(c, 0).await?.parse()?)
}

/// The period picked with ?r=: the last 3, 6, 12 or 24 months, or one year (y2026).
/// The previous period has the same length, for comparison.
pub async fn range(c: &mut MySqlConnection, r: &str) -> Result<Range> {
    let today = today(c).await?;
    let years = years(c).await?;
    Ok(range_for(today, &years, r))
}

fn range_for(today: NaiveDate, years: &[i32], r: &str) -> Range {
    let next = today.with_day(1).expect("day 1 exists") + Months::new(1);
    let year = r.strip_prefix('y').and_then(|y| y.parse::<i32>().ok()).filter(|y| years.contains(y));
    let (key, label, from, to, back) = if let Some(y) = year {
        let from = NaiveDate::from_ymd_opt(y, 1, 1).expect("January 1st exists");
        // The current year runs up to this month only.
        (format!("y{y}"), format!("سنة {y}"), from, (from + Months::new(12)).min(next), 12)
    } else {
        let n: u32 = r.parse().ok().filter(|n| [3, 6, 12, 24].contains(n)).unwrap_or(12);
        (n.to_string(), format!("آخر {n} {}", if n <= 10 { "أشهر" } else { "شهراً" }), next - Months::new(n), next, n)
    };
    Range {
        key,
        label,
        from: from.to_string(),
        to: to.to_string(),
        prev_from: (from - Months::new(back)).to_string(),
        prev_to: (to - Months::new(back)).to_string(),
    }
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct Month {
    pub ym: String,
    pub name: String,
    /// The month that is still running.
    pub current: bool,
    pub n: i64,
    pub pieces: i64,
    pub sales: f64,
    pub disc: f64,
    pub cost: f64,
    pub gross: f64,
    pub known: i64,
    pub missing: i64,
    pub unknown_sales: f64,
    pub expenses: f64,
    /// full, partial, none, or empty when nothing was sold.
    pub state: &'static str,
    pub profit: Option<f64>,
    /// Profit as a percentage of the sales whose cost is known.
    pub margin: Option<f64>,
    pub net: Option<f64>,
}

impl Month {
    fn finish(mut self) -> Self {
        self.state = if self.n > 0 { profit_state(self.known, self.missing) } else { "empty" };
        self.profit = matches!(self.state, "full" | "partial").then(|| round2(self.gross - self.disc));
        let base = self.sales - self.unknown_sales;
        self.margin = self.profit.filter(|_| base > 0.0).map(|p| (p / base * 1000.0).round() / 10.0);
        self.net = match self.profit {
            Some(p) => Some(round2(p - self.expenses)),
            // Nothing sold but money spent: the month lost what it spent.
            None if self.state == "empty" && self.expenses > 0.0 => Some(-round2(self.expenses)),
            None => None,
        };
        self
    }
}

/// Every month of [from, to), including the ones without sales.
pub async fn by_month(c: &mut MySqlConnection, from: &str, to: &str) -> Result<Vec<Month>> {
    #[derive(Deserialize)]
    struct Inv {
        ym: String,
        n: i64,
        sales: f64,
        disc: f64,
    }
    #[derive(Deserialize)]
    struct Items {
        ym: String,
        pieces: i64,
        cost: f64,
        gross: f64,
        missing: i64,
        known: i64,
        unknown_sales: f64,
    }
    #[derive(Deserialize)]
    struct Exp {
        ym: String,
        total: f64,
    }
    let inv: Vec<Inv> = sqlx::query(
        "SELECT DATE_FORMAT(created_at, '%Y-%m') AS ym, COUNT(*) AS n, SUM(total) AS sales, SUM(discount) AS disc
         FROM invoices WHERE status = 'paid' AND created_at >= ? AND created_at < ? GROUP BY ym",
    )
    .bind(from)
    .bind(to)
    .all(c)
    .await?;
    let items: Vec<Items> = sqlx::query(
        "SELECT DATE_FORMAT(i.created_at, '%Y-%m') AS ym, SUM(x.qty) AS pieces, COALESCE(SUM(x.qty * x.cost), 0) AS cost,
                COALESCE(SUM(x.total - x.qty * x.cost), 0) AS gross, SUM(x.cost IS NULL) AS missing, SUM(x.cost IS NOT NULL) AS known,
                SUM(CASE WHEN x.cost IS NULL THEN x.total ELSE 0 END) AS unknown_sales
         FROM invoice_items x JOIN invoices i ON i.id = x.invoice_id
         WHERE i.status = 'paid' AND i.created_at >= ? AND i.created_at < ? GROUP BY ym",
    )
    .bind(from)
    .bind(to)
    .all(c)
    .await?;
    let exp: Vec<Exp> = sqlx::query(
        "SELECT DATE_FORMAT(spent_on, '%Y-%m') AS ym, SUM(amount) AS total FROM expenses WHERE spent_on >= ? AND spent_on < ? GROUP BY ym",
    )
    .bind(from)
    .bind(to)
    .all(c)
    .await?;

    let current = db::day(c, 0).await?[..7].to_owned();
    let (mut day, end): (NaiveDate, NaiveDate) = (from.parse()?, to.parse()?);
    let mut out = Vec::new();
    while day < end {
        let ym = day.format("%Y-%m").to_string();
        let a = inv.iter().find(|r| r.ym == ym);
        let b = items.iter().find(|r| r.ym == ym);
        out.push(
            Month {
                name: month_name(&ym),
                current: ym == current,
                n: a.map_or(0, |r| r.n),
                sales: a.map_or(0.0, |r| r.sales),
                disc: a.map_or(0.0, |r| r.disc),
                pieces: b.map_or(0, |r| r.pieces),
                cost: b.map_or(0.0, |r| r.cost),
                gross: b.map_or(0.0, |r| r.gross),
                known: b.map_or(0, |r| r.known),
                missing: b.map_or(0, |r| r.missing),
                unknown_sales: b.map_or(0.0, |r| r.unknown_sales),
                expenses: exp.iter().find(|r| r.ym == ym).map_or(0.0, |r| r.total),
                ym,
                ..Month::default()
            }
            .finish(),
        );
        day = day + Months::new(1);
    }
    Ok(out)
}

pub fn totals(rows: &[Month]) -> Month {
    let mut t = Month::default();
    for r in rows {
        t.n += r.n;
        t.pieces += r.pieces;
        t.sales += r.sales;
        t.disc += r.disc;
        t.cost += r.cost;
        t.gross += r.gross;
        t.known += r.known;
        t.missing += r.missing;
        t.unknown_sales += r.unknown_sales;
        t.expenses += r.expenses;
    }
    t.finish()
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct Group {
    pub name: String,
    /// The product id, when the product still exists.
    pub pid: Option<i64>,
    pub n: i64,
    pub qty: i64,
    pub sales: f64,
    pub state: &'static str,
    pub profit: Option<f64>,
    #[serde(skip)]
    gross: f64,
    #[serde(skip)]
    known: i64,
    #[serde(skip)]
    missing: i64,
}

impl Group {
    fn finish(&mut self, discount: f64) {
        self.state = profit_state(self.known, self.missing);
        self.profit = (self.state != "none").then(|| round2(self.gross - discount));
    }
}

#[derive(Debug, Serialize)]
pub struct Breakdown {
    /// Profit of products and categories is before invoice discounts: a discount is on the whole invoice.
    pub products: Vec<Group>,
    pub cats: Vec<Group>,
    pub locs: Vec<Group>,
    pub missing_lines: i64,
    pub missing_sales: f64,
}

/// Highest profit first; groups without a known profit go last, by sales.
fn by_profit(a: &Group, b: &Group) -> Ordering {
    let key = |g: &Group| (g.profit.is_some(), g.profit.unwrap_or(0.0), g.sales);
    let (a, b) = (key(a), key(b));
    b.0.cmp(&a.0).then(b.1.total_cmp(&a.1)).then(b.2.total_cmp(&a.2))
}

pub async fn breakdown(c: &mut MySqlConnection, from: &str, to: &str) -> Result<Breakdown> {
    #[derive(Deserialize)]
    struct Row {
        name: String,
        alive: Option<i64>,
        cat: Option<String>,
        n_lines: i64,
        qty: i64,
        sales: f64,
        gross: f64,
        missing: i64,
        unknown_sales: f64,
    }
    // A deleted product stays in its invoices under the name saved there.
    let rows: Vec<Row> = sqlx::query(
        "SELECT MAX(COALESCE(p.name, x.product_name)) AS name, MAX(p.id) AS alive, MAX(p.category) AS cat, COUNT(*) AS n_lines,
                SUM(x.qty) AS qty, SUM(x.total) AS sales, COALESCE(SUM(x.total - x.qty * x.cost), 0) AS gross,
                SUM(x.cost IS NULL) AS missing, SUM(CASE WHEN x.cost IS NULL THEN x.total ELSE 0 END) AS unknown_sales
         FROM invoice_items x JOIN invoices i ON i.id = x.invoice_id LEFT JOIN products p ON p.id = x.product_id
         WHERE i.status = 'paid' AND i.created_at >= ? AND i.created_at < ?
         GROUP BY COALESCE(CONCAT('#', x.product_id), x.product_name)",
    )
    .bind(from)
    .bind(to)
    .all(c)
    .await?;

    let mut products = Vec::new();
    let mut cats: BTreeMap<String, Group> = BTreeMap::new();
    let (mut missing_lines, mut missing_sales) = (0, 0.0);
    for r in rows {
        missing_lines += r.missing;
        missing_sales += r.unknown_sales;
        let cat = match (r.alive, r.cat) {
            (None, _) => "منتجات محذوفة".to_owned(),
            (_, Some(c)) if !c.is_empty() => c,
            _ => "بدون فئة".to_owned(),
        };
        let g = cats.entry(cat.clone()).or_insert_with(|| Group { name: cat, ..Group::default() });
        g.qty += r.qty;
        g.sales += r.sales;
        g.gross += r.gross;
        g.known += r.n_lines - r.missing;
        g.missing += r.missing;

        let mut p = Group {
            name: r.name,
            pid: r.alive,
            qty: r.qty,
            sales: r.sales,
            gross: r.gross,
            known: r.n_lines - r.missing,
            missing: r.missing,
            ..Group::default()
        };
        p.finish(0.0);
        products.push(p);
    }
    let mut cats: Vec<Group> = cats.into_values().collect();
    cats.iter_mut().for_each(|g| g.finish(0.0));
    products.sort_by(by_profit);
    cats.sort_by(by_profit);

    Ok(Breakdown { products, cats, locs: by_location(c, from, to).await?, missing_lines, missing_sales })
}

async fn by_location(c: &mut MySqlConnection, from: &str, to: &str) -> Result<Vec<Group>> {
    #[derive(Deserialize)]
    struct Head {
        loc: i64,
        n: i64,
        sales: f64,
        disc: f64,
    }
    #[derive(Deserialize)]
    struct Lines {
        loc: i64,
        qty: i64,
        gross: f64,
        missing: i64,
        known: i64,
    }
    let heads: Vec<Head> = sqlx::query(
        "SELECT location_id AS loc, COUNT(*) AS n, SUM(total) AS sales, SUM(discount) AS disc
         FROM invoices WHERE status = 'paid' AND created_at >= ? AND created_at < ? GROUP BY loc",
    )
    .bind(from)
    .bind(to)
    .all(c)
    .await?;
    let lines: Vec<Lines> = sqlx::query(
        "SELECT i.location_id AS loc, SUM(x.qty) AS qty, COALESCE(SUM(x.total - x.qty * x.cost), 0) AS gross,
                SUM(x.cost IS NULL) AS missing, SUM(x.cost IS NOT NULL) AS known
         FROM invoice_items x JOIN invoices i ON i.id = x.invoice_id
         WHERE i.status = 'paid' AND i.created_at >= ? AND i.created_at < ? GROUP BY loc",
    )
    .bind(from)
    .bind(to)
    .all(c)
    .await?;
    let lines: HashMap<i64, Lines> = lines.into_iter().map(|l| (l.loc, l)).collect();

    let mut out = Vec::new();
    for loc in crate::settings::locations(c).await? {
        let mut g = Group { name: loc.name, ..Group::default() };
        let mut discount = 0.0;
        if let Some(h) = heads.iter().find(|h| h.loc == loc.id) {
            (g.n, g.sales, discount) = (h.n, h.sales, h.disc);
        }
        if let Some(l) = lines.get(&loc.id) {
            (g.qty, g.gross, g.known, g.missing) = (l.qty, l.gross, l.known, l.missing);
        }
        g.finish(discount);
        out.push(g);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn month(n: i64, gross: f64, disc: f64, known: i64, missing: i64, sales: f64, unknown_sales: f64, expenses: f64) -> Month {
        Month { n, gross, disc, known, missing, sales, unknown_sales, expenses, ..Month::default() }.finish()
    }

    #[test]
    fn profit_margin_and_net() {
        let m = month(2, 50.0, 10.0, 3, 0, 200.0, 0.0, 15.0);
        assert_eq!((m.state, m.profit, m.margin, m.net), ("full", Some(40.0), Some(20.0), Some(25.0)));
    }

    #[test]
    fn a_month_with_unknown_costs_shows_no_profit() {
        let m = month(2, 0.0, 0.0, 0, 3, 200.0, 200.0, 15.0);
        assert_eq!((m.state, m.profit, m.margin, m.net), ("none", None, None, None));
    }

    #[test]
    fn expenses_without_sales_are_a_loss() {
        let m = month(0, 0.0, 0.0, 0, 0, 0.0, 0.0, 15.0);
        assert_eq!((m.state, m.profit, m.net), ("empty", None, Some(-15.0)));
    }

    #[test]
    fn ranges() {
        let today = NaiveDate::from_ymd_opt(2026, 12, 21).unwrap();
        let r = range_for(today, &[2026, 2025], "3");
        assert_eq!((r.from.as_str(), r.to.as_str(), r.prev_from.as_str()), ("2026-10-01", "2027-01-01", "2026-07-01"));
        let r = range_for(today, &[2026, 2025], "y2025");
        assert_eq!((r.from.as_str(), r.to.as_str(), r.prev_from.as_str()), ("2025-01-01", "2026-01-01", "2024-01-01"));
        assert_eq!(range_for(today, &[2026], "y1999").key, "12");
        assert_eq!(month_name("2026-11"), "تشرين الثاني 2026");
    }
}
