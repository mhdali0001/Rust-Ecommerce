//! What every request shares: settings, database pool, texts, renderer and small in-memory stores.

use std::collections::HashMap;
use std::net::{IpAddr, SocketAddr};
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use axum::extract::{ConnectInfo, Request};
use axum::http::HeaderMap;
use serde_json::Value;
use sqlx::MySqlPool;

use crate::admin::Flash;
use crate::config::Config;
use crate::inertia::Renderer;
use crate::site::Site;

pub struct App {
    pub cfg: Config,
    pub pool: MySqlPool,
    pub site: Site,
    pub renderer: Renderer,
    /// Signs sessions and review forms.
    pub secret: String,
    /// Where product pictures are stored.
    pub uploads: PathBuf,
    pub flashes: Flashes,
    pub form_limit: Limiter,
}

impl App {

    /// The visitor's address. Behind Nginx it comes from X-Real-IP; otherwise that header is ignored,
    /// because anyone could send it.
    pub fn client_ip<B>(&self, request: &Request<B>) -> String {
        let peer = request.extensions().get::<ConnectInfo<SocketAddr>>().map(|c| c.0.ip());
        let forwarded = request.headers().get("x-real-ip").and_then(|v| v.to_str().ok()).and_then(|v| v.trim().parse::<IpAddr>().ok());
        let ip = if self.cfg.trust_proxy { forwarded.or(peer) } else { peer };
        ip.map_or_else(|| "0.0.0.0".to_owned(), |ip| ip.to_string())
    }

    pub fn is_https(&self, headers: &HeaderMap) -> bool {
        self.cfg.trust_proxy && headers.get("x-forwarded-proto").is_some_and(|v| v == "https")
    }
}

/// Messages waiting for the next page of a dashboard session. Lost on restart, which is harmless.
#[derive(Default)]
pub struct Flashes(Mutex<HashMap<String, (Instant, Vec<Value>)>>);

impl Flashes {
    pub fn push(&self, session: &str, flash: Flash) {
        let mut map = self.0.lock().unwrap_or_else(|e| e.into_inner());
        map.retain(|_, (at, _)| at.elapsed() < Duration::from_secs(600));
        let entry = map.entry(session.to_owned()).or_insert_with(|| (Instant::now(), Vec::new()));
        entry.0 = Instant::now();
        entry.1.push(flash.into_value());
    }

    pub fn take(&self, session: &str) -> Vec<Value> {
        self.0.lock().unwrap_or_else(|e| e.into_inner()).remove(session).map(|(_, list)| list).unwrap_or_default()
    }
}

/// Allows a few requests per minute from one address.
pub struct Limiter {
    per_minute: usize,
    seen: Mutex<HashMap<String, Vec<Instant>>>,
}

impl Limiter {
    pub fn new(per_minute: usize) -> Self {
        Self { per_minute, seen: Mutex::default() }
    }

    pub fn allow(&self, key: &str) -> bool {
        let mut seen = self.seen.lock().unwrap_or_else(|e| e.into_inner());
        seen.retain(|_, times| {
            times.retain(|t| t.elapsed() < Duration::from_secs(60));
            !times.is_empty()
        });
        let times = seen.entry(key.to_owned()).or_default();
        if times.len() >= self.per_minute {
            return false;
        }
        times.push(Instant::now());
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_limit_is_per_address() {
        let l = Limiter::new(2);
        assert!(l.allow("a") && l.allow("a"));
        assert!(!l.allow("a"));
        assert!(l.allow("b"));
    }
}
