//! Downloads: the stock list and the profit report as CSV, and a full SQL backup.

use sqlx::MySqlConnection;

use crate::db::{self, Fetch};
use crate::error::Result;
use crate::products;
use crate::reports::{self, Month, Range};
use crate::settings::{Settings, locations};

/// Lets Excel recognise the Arabic text as UTF-8.
const BOM: &str = "\u{FEFF}";

/// Tables in the backup, parents before children.
const TABLES: [&str; 10] = [
    "settings", "locations", "products", "stock", "product_images", "invoices", "invoice_items", "movements", "expenses", "reviews",

];

fn row(cells: &[String]) -> String {
    let quote = |s: &String| {
        // A cell that starts like a formula would be run by Excel: show it as text.
        let formula = s.starts_with(['=', '@', '\t']) || (s.starts_with(['+', '-']) && s.parse::<f64>().is_err());
        let s = if formula { format!("'{s}") } else { s.clone() };
        if s.contains([',', '"', '\n', '\r']) { format!("\"{}\"", s.replace('"', "\"\"")) } else { s }
    };
    cells.iter().map(quote).collect::<Vec<_>>().join(",") + "\r\n"
}

fn number(v: Option<f64>) -> String {
    v.map_or(String::new(), |v| v.to_string())
}

pub async fn stock_csv(c: &mut MySqlConnection) -> Result<String> {
    let rate = Settings::load(c).await?.usd_rate();
    let locs = locations(c).await?;
    let place = |i: usize| locs.get(i).map_or(String::new(), |l| l.name.clone());
    let mut out = BOM.to_owned();
    out += &row(&[
        "الكود".into(), "المنتج".into(), "الفئة".into(), "السعر".into(), "التكلفة ($)".into(), "التكلفة بسعر الصرف الحالي".into(),
        place(0), place(1), "الإجمالي".into(), "حد التنبيه".into(),
    ]);
    for p in products::active(c, rate).await? {
        out += &row(&[
            p.code.unwrap_or_default(), p.name, p.category.unwrap_or_default(), p.price.to_string(), number(p.cost_usd), number(p.cost),
            p.q1.to_string(), p.q2.to_string(), p.total.to_string(), p.min_qty.to_string(),
        ]);
    }
    Ok(out)
}

pub async fn report_csv(c: &mut MySqlConnection, range: &Range) -> Result<String> {
    let months = reports::by_month(c, &range.from, &range.to).await?;
    let line = |name: String, m: &Month| {
        let note = match m.state {
            "partial" => "تقريبي — بعض المنتجات بلا تكلفة",
            "none" => "التكلفة غير مسجلة",
            _ => "",
        };
        row(&[
            name, m.n.to_string(), m.pieces.to_string(), m.sales.to_string(), m.disc.to_string(), m.cost.to_string(), number(m.profit),
            number(m.margin), m.expenses.to_string(), number(m.net), note.into(),
        ])
    };
    let mut out = BOM.to_owned();
    out += &row(&[format!("تقرير الأرباح — {}", range.label)]);
    out += &row(
        &["الشهر", "الفواتير", "القطع", "المبيعات", "الخصومات", "التكلفة", "ربح المبيعات", "هامش الربح %", "المصاريف", "الصافي بعد المصاريف", "ملاحظة"]
            .map(String::from),
    );
    for m in months.iter().rev() {
        out += &line(m.name.clone(), m);
    }
    out += &line("المجموع".into(), &reports::totals(&months));
    Ok(out)
}

/// Every table as SQL. The signing key stays out of the file.
pub async fn backup_sql(c: &mut MySqlConnection) -> Result<String> {
    let mut out = format!("-- AROMENZA backup, {}\n\nSET NAMES utf8mb4;\nSET FOREIGN_KEY_CHECKS = 0;\n\n", db::day(c, 0).await?);
    for table in TABLES {
        #[derive(serde::Deserialize)]
        struct Create {
            #[serde(rename = "Create Table")]
            sql: String,
        }
        let create: Create = sqlx::query(&format!("SHOW CREATE TABLE `{table}`")).one(c).await?;
        out += &format!("DROP TABLE IF EXISTS `{table}`;\n{};\n\n", create.sql);

        // QUOTE() escapes every value and writes NULL as NULL.
        let columns: Vec<String> = sqlx::query(
            "SELECT CAST(COLUMN_NAME AS CHAR) FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = DATABASE() AND TABLE_NAME = ? ORDER BY ORDINAL_POSITION",
        )
        .bind(table)
        .column(c)
        .await?;
        let values = columns.iter().map(|n| format!("QUOTE(`{n}`)")).collect::<Vec<_>>().join(", ', ', ");
        let names = columns.iter().map(|n| format!("`{n}`")).collect::<Vec<_>>().join(", ");
        let filter = if table == "settings" { r"WHERE `name` <> 'app_secret'" } else { "" };
        for line in sqlx::query(&format!("SELECT CONCAT({values}) FROM `{table}` {filter}")).column::<String>(c).await? {
            out += &format!("INSERT INTO `{table}` ({names}) VALUES ({line});\n");
        }
        out.push('\n');
    }
    Ok(out + "SET FOREIGN_KEY_CHECKS = 1;\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn csv_cells_are_quoted_and_never_formulas() {
        let cells = ["a,b", "say \"hi\"", "=1+1", "-5", "+963 933", "عطر"].map(String::from);
        assert_eq!(row(&cells), "\"a,b\",\"say \"\"hi\"\"\",'=1+1,-5,'+963 933,عطر\r\n");
    }
}
