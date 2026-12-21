//! MySQL access: connecting, creating the schema, and turning rows into typed values.
//!
//! Rows go through `serde`: a generic converter turns each cell into JSON, and the target struct picks what
//! it needs. DECIMAL columns become numbers, dates become "YYYY-MM-DD HH:MM:SS" text, TINYINT(1) becomes a bool.

use anyhow::Context;
use serde::de::DeserializeOwned;
use serde_json::{Map, Number, Value};
use sqlx::mysql::{MySqlArguments, MySqlConnectOptions, MySqlPool, MySqlPoolOptions, MySqlRow};
use sqlx::query::Query;
use sqlx::{Column, ConnectOptions, Connection, Executor, MySql, MySqlConnection, Row, TypeInfo, ValueRef};

use crate::config::DbConfig;
use crate::error::Result;

const SCHEMA: &str = include_str!("../schema.sql");
const SCHEMA_VERSION: &str = "1";

pub fn options(cfg: &DbConfig) -> MySqlConnectOptions {
    MySqlConnectOptions::new()
        .host(&cfg.host)
        .port(cfg.port)
        .username(&cfg.user)
        .password(&cfg.pass)
        .charset("utf8mb4")
        .collation("utf8mb4_unicode_ci")
        .timezone(Some(cfg.timezone.clone()))
}

/// Opens the pool. On the first run it also creates the database and its tables.
pub async fn connect(cfg: &DbConfig) -> anyhow::Result<MySqlPool> {
    let mut c = options(cfg).connect().await.context("could not connect to MySQL: check DB_* in .env")?;
    c.execute(format!("CREATE DATABASE IF NOT EXISTS `{}` CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci", cfg.name).as_str())
        .await?;
    c.close().await?;

    let pool = MySqlPoolOptions::new().max_connections(10).connect_with(options(cfg).database(&cfg.name)).await?;
    migrate(&pool).await?;
    Ok(pool)
}

async fn migrate(pool: &MySqlPool) -> anyhow::Result<()> {
    let mut c = pool.acquire().await?;
    let version: Result<Option<String>> =
        sqlx::query("SELECT `value` FROM settings WHERE `name` = 'schema_version'").scalar(&mut c).await;
    if matches!(version, Ok(Some(ref v)) if v == SCHEMA_VERSION) {
        return Ok(());
    }
    sqlx::raw_sql(SCHEMA).execute(&mut *c).await.context("could not create the tables")?;
    sqlx::query("REPLACE INTO settings (`name`, `value`) VALUES ('schema_version', ?)").bind(SCHEMA_VERSION).execute(&mut *c).await?;
    tracing::info!("database schema is ready");
    Ok(())
}

/// Typed reads on top of a prepared query.
pub trait Fetch {
    async fn all<T: DeserializeOwned>(self, c: &mut MySqlConnection) -> Result<Vec<T>>;
    async fn opt<T: DeserializeOwned>(self, c: &mut MySqlConnection) -> Result<Option<T>>;
    async fn one<T: DeserializeOwned>(self, c: &mut MySqlConnection) -> Result<T>;
    /// The first column of the first row. `None` when there is no row or the value is NULL.
    async fn scalar<T: DeserializeOwned>(self, c: &mut MySqlConnection) -> Result<Option<T>>;
    /// The first column of every row.
    async fn column<T: DeserializeOwned>(self, c: &mut MySqlConnection) -> Result<Vec<T>>;
    /// Runs the statement and returns the number of affected rows.
    async fn run(self, c: &mut MySqlConnection) -> Result<u64>;
    /// Runs an INSERT and returns the new id.
    async fn insert(self, c: &mut MySqlConnection) -> Result<i64>;
}

impl Fetch for Query<'_, MySql, MySqlArguments> {
    async fn all<T: DeserializeOwned>(self, c: &mut MySqlConnection) -> Result<Vec<T>> {
        self.fetch_all(c).await?.iter().map(typed).collect()
    }

    async fn opt<T: DeserializeOwned>(self, c: &mut MySqlConnection) -> Result<Option<T>> {
        self.fetch_optional(c).await?.as_ref().map(typed).transpose()
    }

    async fn one<T: DeserializeOwned>(self, c: &mut MySqlConnection) -> Result<T> {
        typed(&self.fetch_one(c).await?)
    }

    async fn scalar<T: DeserializeOwned>(self, c: &mut MySqlConnection) -> Result<Option<T>> {
        let Some(row) = self.fetch_optional(c).await? else { return Ok(None) };
        Ok(serde_json::from_value(cell(&row, 0)?)?)
    }

    async fn column<T: DeserializeOwned>(self, c: &mut MySqlConnection) -> Result<Vec<T>> {
        self.fetch_all(c).await?.iter().map(|r| Ok(serde_json::from_value(cell(r, 0)?)?)).collect()
    }

    async fn run(self, c: &mut MySqlConnection) -> Result<u64> {
        Ok(self.execute(c).await?.rows_affected())
    }

    async fn insert(self, c: &mut MySqlConnection) -> Result<i64> {
        Ok(self.execute(c).await?.last_insert_id() as i64)
    }
}

fn typed<T: DeserializeOwned>(row: &MySqlRow) -> Result<T> {
    let mut map = Map::new();
    for (i, column) in row.columns().iter().enumerate() {
        map.insert(column.name().to_owned(), cell(row, i)?);
    }
    Ok(serde_json::from_value(Value::Object(map))?)
}

fn cell(row: &MySqlRow, i: usize) -> anyhow::Result<Value> {
    let raw = row.try_get_raw(i)?;
    if raw.is_null() {
        return Ok(Value::Null);
    }
    let kind = raw.type_info().name().to_owned();
    Ok(match kind.as_str() {
        "BOOLEAN" => row.try_get::<bool, _>(i)?.into(),
        k if k.ends_with("INT") => row.try_get::<i64, _>(i)?.into(),
        k if k.ends_with("INT UNSIGNED") => row.try_get::<u64, _>(i)?.into(),
        "DECIMAL" => {
            use rust_decimal::prelude::ToPrimitive;
            let d = row.try_get::<rust_decimal::Decimal, _>(i)?;
            // SUM() of whole numbers is a DECIMAL without decimals: keep it an integer.
            match d.to_i64() {
                Some(v) if d.scale() == 0 => v.into(),
                _ => float(d.to_f64().unwrap_or(0.0)),
            }
        }
        "FLOAT" => float(row.try_get::<f32, _>(i)?.into()),
        "DOUBLE" => float(row.try_get::<f64, _>(i)?),
        "DATETIME" | "TIMESTAMP" => {
            row.try_get_unchecked::<chrono::NaiveDateTime, _>(i)?.format("%Y-%m-%d %H:%M:%S").to_string().into()
        }
        "DATE" => row.try_get::<chrono::NaiveDate, _>(i)?.format("%Y-%m-%d").to_string().into(),
        k if k.contains("BLOB") || k.contains("BINARY") => {
            String::from_utf8_lossy(&row.try_get_unchecked::<Vec<u8>, _>(i)?).into_owned().into()
        }
        _ => row.try_get_unchecked::<String, _>(i)?.into(),
    })
}

fn float(v: f64) -> Value {
    Number::from_f64(v).map_or(Value::Null, Value::Number)
}

/// Today's date (or `offset` days from it) in the database time zone, as YYYY-MM-DD.
pub async fn day(c: &mut MySqlConnection, offset: i64) -> Result<String> {
    Ok(sqlx::query("SELECT CAST(CURDATE() + INTERVAL ? DAY AS CHAR)").bind(offset).scalar(c).await?.unwrap_or_default())
}
