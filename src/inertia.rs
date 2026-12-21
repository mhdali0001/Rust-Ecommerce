//! The server side of the Inertia protocol, which connects the Rust routes to the Vue pages.
//!
//! The first visit gets a full HTML document that carries the page data as JSON. Later visits send an
//! `X-Inertia` header and get only the JSON. When the frontend was rebuilt meanwhile, the versions
//! differ and a 409 makes the browser load the page anew.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use axum::http::header::{CONTENT_TYPE, HeaderName, VARY};
use axum::http::{HeaderMap, HeaderValue, Method, StatusCode};
use axum::response::{Html, IntoResponse, Response};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::config::Config;
use crate::util::esc;

const LOCATION: HeaderName = HeaderName::from_static("x-inertia-location");
const INERTIA: HeaderName = HeaderName::from_static("x-inertia");

/// The two Vue apps. They are separate bundles, so visitors never download the dashboard.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bundle {
    Site,
    Admin,
}

impl Bundle {
    fn entry(self) -> &'static str {
        match self {
            Self::Site => "frontend/js/app.js",
            Self::Admin => "frontend/js/admin.js",
        }
    }

    fn pages(self) -> &'static str {
        match self {
            Self::Site => "frontend/js/pages",
            Self::Admin => "frontend/js/admin/pages",
        }
    }
}

pub struct Page {
    pub bundle: Bundle,
    pub component: &'static str,
    pub props: Value,
    /// The address of this page with its query string.
    pub url: String,
    pub status: StatusCode,
    /// Plain HTML shown until Vue starts, for search engines and slow connections.
    pub fallback: String,
}

impl Page {
    pub fn site(component: &'static str, props: Value, url: impl Into<String>) -> Self {
        Self { bundle: Bundle::Site, component, props, url: url.into(), status: StatusCode::OK, fallback: String::new() }
    }

    pub fn admin(component: &'static str, props: Value, url: impl Into<String>) -> Self {
        Self { bundle: Bundle::Admin, ..Self::site(component, props, url) }
    }

    pub fn status(mut self, status: StatusCode) -> Self {
        self.status = status;
        self
    }

    pub fn fallback(mut self, html: String) -> Self {
        self.fallback = html;
        self
    }
}

pub struct Renderer {
    manifest: Value,
    version: String,
    dev_url: Option<String>,
    umami: String,
    prerendered: HashMap<String, String>,
}

impl Renderer {
    pub fn load(root: &Path, cfg: &Config) -> anyhow::Result<Self> {
        let manifest = match std::fs::read(root.join("public/build/manifest.json")) {
            Ok(bytes) => serde_json::from_slice(&bytes)?,
            Err(_) if cfg.vite_dev_url.is_some() => Value::Null,
            Err(_) => anyhow::bail!("the frontend is not built yet: run `npm install` and `npm run build`"),
        };
        let mut prerendered = HashMap::new();
        for entry in std::fs::read_dir(prerender_dir(root)).into_iter().flatten().flatten() {
            let path = entry.path();
            if path.extension().is_some_and(|e| e == "html") {
                let key = path.file_stem().unwrap_or_default().to_string_lossy().into_owned();
                prerendered.insert(key, std::fs::read_to_string(&path)?);
            }
        }
        Ok(Self {
            version: hex::encode(&Sha256::digest(manifest.to_string())[..8]),
            manifest,
            dev_url: cfg.vite_dev_url.clone(),
            umami: format!(
                r#"<script defer src="https://cloud.umami.is/script.js" data-website-id="{}" data-domains="{}" data-do-not-track="true"></script>"#,
                esc(&cfg.umami_id),
                esc(&cfg.umami_domains)
            ),
            prerendered,
        })
    }

    pub fn prerendered_count(&self) -> usize {
        self.prerendered.len()
    }

    fn version(&self, bundle: Bundle) -> String {
        format!("{}-{}", if bundle == Bundle::Site { "s" } else { "a" }, self.version)
    }

    pub fn object(&self, page: &Page) -> Value {
        json!({ "component": page.component, "props": page.props, "url": page.url, "version": self.version(page.bundle) })
    }

    pub fn respond(&self, method: &Method, headers: &HeaderMap, page: Page) -> Response {
        let object = self.object(&page);
        let is_inertia = headers.contains_key(INERTIA);
        if is_inertia && *method == Method::GET && headers.get("x-inertia-version").map(HeaderValue::as_bytes) != object["version"].as_str().map(str::as_bytes) {
            return location(&page.url);
        }
        let mut response = if is_inertia {
            let mut r = object.to_string().into_response();
            r.headers_mut().insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));
            r.headers_mut().insert(INERTIA, HeaderValue::from_static("true"));
            r
        } else {
            Html(self.document(&page, &object)).into_response()
        };
        *response.status_mut() = page.status;
        response.headers_mut().insert(VARY, HeaderValue::from_static("X-Inertia"));
        response
    }

    fn document(&self, page: &Page, object: &Value) -> String {
        let site = page.bundle == Bundle::Site;
        let locale = page.props["locale"].as_str().unwrap_or("ar");
        let dir = if locale == "ar" { "rtl" } else { "ltr" };
        let title = page.props["seo"]["title"].as_str().or(page.props["title"].as_str()).unwrap_or("AROMENZA");
        let tags: String = page.props["seo"]["tags"].as_array().into_iter().flatten().map(tag_html).collect();
        let robots = if site { "" } else { "<meta name=\"robots\" content=\"noindex, nofollow\">\n" };
        let umami = if site { self.umami.as_str() } else { "" };
        let manifest = if site { "/site.webmanifest" } else { "/admin.webmanifest" };
        // "<" must not appear inside a script tag.
        let data = object.to_string().replace('<', "\\u003C").replace('>', "\\u003E");
        let body = match self.prerendered.get(&prerender_key(object)) {
            Some(html) if site && self.dev_url.is_none() => format!(r#"<div data-server-rendered="true" id="app">{html}</div>"#),
            _ => format!(r#"<div id="app">{}</div>"#, page.fallback),
        };
        format!(
            r##"<!DOCTYPE html>
<html lang="{locale}" dir="{dir}">
<head>
<meta charset="utf-8">
<title>{title}</title>
<meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover">
<meta name="color-scheme" content="light">
<meta name="theme-color" content="#F3EEE6">
{robots}<link rel="icon" href="/favicon.ico" sizes="32x32">
<link rel="icon" href="/favicon.svg" type="image/svg+xml">
<link rel="apple-touch-icon" href="/apple-touch-icon.png">
<link rel="manifest" href="{manifest}">
{tags}<script>document.documentElement.classList.add('js');</script>
{umami}
{assets}
</head>
<body>
<script data-page="app" type="application/json">{data}</script>{body}
</body>
</html>
"##,
            title = esc(title),
            assets = self.assets(page),
        )
    }

    /// Style, script and preload tags for the bundle and the page's own chunk.
    fn assets(&self, page: &Page) -> String {
        let entry = page.bundle.entry();
        if let Some(dev) = &self.dev_url {
            return format!(r#"<script type="module" src="{dev}/@vite/client"></script><script type="module" src="{dev}/{entry}"></script>"#);
        }
        let chunk = format!("{}/{}.vue", page.bundle.pages(), page.component);
        let (mut css, mut js) = (Vec::new(), Vec::new());
        for key in [entry, chunk.as_str()] {
            self.collect(key, &mut css, &mut js);
        }
        let main = self.manifest[entry]["file"].as_str().unwrap_or("").to_owned();
        let mut out = String::new();
        for file in css {
            out += &format!("<link rel=\"stylesheet\" href=\"/build/{file}\">\n");
        }
        for file in js.iter().filter(|f| **f != main) {
            out += &format!("<link rel=\"modulepreload\" href=\"/build/{file}\">\n");
        }
        out + &format!(r#"<script type="module" src="/build/{main}"></script>"#)
    }

    fn collect(&self, key: &str, css: &mut Vec<String>, js: &mut Vec<String>) {
        let chunk = &self.manifest[key];
        let Some(file) = chunk["file"].as_str() else { return };
        if js.iter().any(|f| f == file) {
            return;
        }
        js.push(file.to_owned());
        for import in chunk["imports"].as_array().into_iter().flatten().filter_map(Value::as_str) {
            self.collect(import, css, js);
        }
        for style in chunk["css"].as_array().into_iter().flatten().filter_map(Value::as_str) {
            if !css.iter().any(|f| f == style) {
                css.push(style.to_owned());
            }
        }
    }
}

/// Tells the browser to load an address with a full page visit.
pub fn location(url: &str) -> Response {
    let mut r = StatusCode::CONFLICT.into_response();
    if let Ok(v) = HeaderValue::from_str(url) {
        r.headers_mut().insert(LOCATION, v);
    }
    r
}

fn tag_html(tag: &Value) -> String {
    let name = tag["tag"].as_str().unwrap_or("meta");
    let attrs: String = tag["attrs"]
        .as_object()
        .into_iter()
        .flatten()
        .map(|(k, v)| format!(" {}=\"{}\"", esc(k), esc(v.as_str().unwrap_or(""))))
        .collect();
    match tag["text"].as_str() {
        Some(text) if name == "script" => format!("<script data-seo{attrs}>{text}</script>\n"),
        _ => format!("<{name} data-seo{attrs}>\n"),
    }
}

pub fn prerender_dir(root: &Path) -> PathBuf {
    root.join("storage/prerendered")
}

/// Prerendered HTML is stored under everything it depends on. After a change of texts or code the key no
/// longer matches and the page is rendered in the browser, so outdated HTML is never served.
pub fn prerender_key(object: &Value) -> String {
    let input = json!([object["component"], object["props"], object["version"]]).to_string();
    hex::encode(&Sha256::digest(input)[..16])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tags_are_escaped() {
        let html = tag_html(&json!({ "tag": "meta", "attrs": { "name": "description", "content": "\"><script>" } }));
        assert_eq!(html, "<meta data-seo name=\"description\" content=\"&quot;&gt;&lt;script&gt;\">\n");
    }

    #[test]
    fn the_prerender_key_changes_with_the_props() {
        let a = json!({ "component": "Home", "props": { "a": 1 }, "version": "s-1", "url": "/" });
        let mut b = a.clone();
        b["url"] = "/?utm_source=x".into();
        assert_eq!(prerender_key(&a), prerender_key(&b), "the query string does not change the page");
        b["props"]["a"] = 2.into();
        assert_ne!(prerender_key(&a), prerender_key(&b));
    }
}
