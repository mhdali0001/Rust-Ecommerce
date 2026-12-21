//! One error type for the whole app.
//!
//! `User` carries an Arabic message that is safe to show in the dashboard or the store.
//! Everything else is `Internal`: it is logged, and the visitor only sees a generic message.

use axum::http::StatusCode;
use axum::response::{Html, IntoResponse, Response};

#[derive(Debug)]
pub enum Error {
    User(String),
    Internal(anyhow::Error),
}

pub type Result<T, E = Error> = std::result::Result<T, E>;

impl Error {
    pub fn user(message: impl Into<String>) -> Self {
        Self::User(message.into())
    }

    /// The message to show to the person, or `None` for internal failures.
    pub fn public_message(&self) -> Option<&str> {
        match self {
            Self::User(m) => Some(m),
            Self::Internal(_) => None,
        }
    }

    /// MySQL error 1062: a unique key already has this value.
    pub fn is_duplicate_key(&self) -> bool {
        let Self::Internal(e) = self else { return false };
        e.downcast_ref::<sqlx::Error>()
            .and_then(|e| e.as_database_error())
            .is_some_and(|e| e.is_unique_violation())
    }
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::User(m) => f.write_str(m),
            Self::Internal(e) => write!(f, "{e:#}"),
        }
    }
}

impl<E: Into<anyhow::Error>> From<E> for Error {
    fn from(e: E) -> Self {
        Self::Internal(e.into())
    }
}

impl IntoResponse for Error {
    fn into_response(self) -> Response {
        let (status, message) = match &self {
            Self::Internal(e) => {
                tracing::error!("{e:?}");
                (StatusCode::INTERNAL_SERVER_ERROR, "حدث خطأ غير متوقع — لم تكتمل العملية. حاول مرة أخرى بعد قليل.")
            }
            Self::User(m) => (StatusCode::UNPROCESSABLE_ENTITY, m.as_str()),
        };
        (status, Html(error_page(message))).into_response()
    }
}

fn error_page(message: &str) -> String {
    format!(
        r#"<!doctype html><html lang="ar" dir="rtl"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1"><meta name="robots" content="noindex"><title>AROMENZA</title><style>@font-face{{font-family:"Readex Pro";src:url(/fonts/readex-pro-arabic-400.woff2)}}body{{margin:0;min-height:100vh;display:grid;place-items:center;background:#f3eee6;color:#1e1e1e;font:16px/1.7 "Readex Pro",sans-serif}}main{{max-width:480px;margin:24px;padding:32px;background:#fff;border:1px solid #ddd5c9}}a{{color:#4e3426}}</style></head><body><main><p>{}</p><p><a href="">إعادة المحاولة</a></p></main></body></html>"#,
        crate::util::esc(message)
    )
}

/// Returns early with a message for the person: `bail_user!("الكمية {q} غير كافية")`.
#[macro_export]
macro_rules! bail_user {
    ($($arg:tt)*) => { return Err($crate::error::Error::User(format!($($arg)*))) };
}
