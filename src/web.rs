//! Public routes: the AROMENZA pages, the store, the contact forms, the sitemap and static files.

use std::path::Path as FsPath;
use std::sync::Arc;

use axum::extract::{Path, Request, State};
use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE, LOCATION};
use axum::http::{HeaderMap, HeaderValue, Method, StatusCode, Uri};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde_json::{Value, json};
use tower::ServiceExt;
use tower_http::compression::CompressionLayer;
use tower_http::services::ServeDir;
use tower_http::set_header::SetResponseHeaderLayer;

use crate::admin;
use crate::app::App;
use crate::error::Result;
use crate::forms::{self, Outcome};
use crate::inertia::Page;
use crate::products;
use crate::reviews;
use crate::shop::{self, Built, Shop};
use crate::site::{LOCALES, component, path, static_pages};
use crate::util::Input;

const FORM_LIMIT: usize = 64 * 1024;

pub fn router(app: Arc<App>, root: &FsPath) -> Router {
    let mut r = Router::new();
    for locale in LOCALES {
        for page in static_pages() {
            r = r.route(&path(locale, page), get(move |s, m, u, h| static_page(s, m, u, h, locale, page)));
        }
        let store = path(locale, "shop");
        r = r
            .route(&store, get(move |s, m, u, h| shop_page(s, m, u, h, locale, None)))
            .route(&format!("{store}c/{{slug}}/"), get(move |s, m, u, h, Path(slug): Path<String>| shop_page(s, m, u, h, locale, Some(slug))))
            .route(&format!("{store}p/{{slug}}/"), get(move |s, m, u, h, Path(slug): Path<String>| item_page(s, m, u, h, locale, slug)));
    }

    let files = |dir: &str, cache: &'static str| {
        Router::new()
            .fallback_service(ServeDir::new(root.join(dir)))
            .layer(SetResponseHeaderLayer::overriding(CACHE_CONTROL, HeaderValue::from_static(cache)))
    };
    // Built files and pictures never change under the same name.
    const FOREVER: &str = "public, max-age=31536000, immutable";

    r.merge(admin::router())
        .route("/forms/{kind}", post(form))
        .route("/reviews/{product}", post(review))
        .route("/sitemap.xml", get(sitemap))
        .route("/sitemap-index.xml", get(|| async { permanent("/sitemap.xml") }))
        .route("/robots.txt", get(robots))
        .nest("/build", files("public/build", FOREVER))
        .nest("/uploads/products", files("uploads/products", FOREVER))
        .fallback(fallback)
        .layer(axum::middleware::from_fn(security_headers))
        .layer(CompressionLayer::new())
        .with_state(app)
}

async fn security_headers(request: Request, next: Next) -> Response {
    let mut r = next.run(request).await;
    for (name, value) in [
        ("x-content-type-options", "nosniff"),
        ("x-frame-options", "SAMEORIGIN"),
        ("referrer-policy", "strict-origin-when-cross-origin"),
        // The dashboard scans barcodes and reads the location of a delivery.
        ("permissions-policy", "camera=(self), geolocation=(self), microphone=()"),
    ] {
        r.headers_mut().insert(name, HeaderValue::from_static(value));
    }
    r
}

fn permanent(to: &str) -> Response {
    let mut r = StatusCode::MOVED_PERMANENTLY.into_response();
    r.headers_mut().insert(LOCATION, HeaderValue::from_str(to).unwrap_or(HeaderValue::from_static("/")));
    r
}

fn with_query(path: &str, uri: &Uri) -> String {
    uri.query().map_or_else(|| path.to_owned(), |q| format!("{path}?{q}"))
}

async fn static_page(
    State(app): State<Arc<App>>, method: Method, uri: Uri, headers: HeaderMap, locale: &'static str, page: &'static str,
) -> Response {
    let props = app.site.static_props(locale, page);
    app.renderer.respond(&method, &headers, Page::site(component(page), props, with_query(uri.path(), &uri)))
}

/* ---------- Store ---------- */

async fn shop_page(
    State(app): State<Arc<App>>, method: Method, uri: Uri, headers: HeaderMap, locale: &'static str, slug: Option<String>,
) -> Result<Response> {
    let mut c = app.pool.acquire().await?;
    let shop = Shop::load(&mut c, &app.site, locale).await?;
    let category = match slug {
        None => None,
        Some(slug) => match shop.category(&slug) {
            Some(category) => Some(category),
            // Renamed, emptied, or the store is closed: the store page is the closest match.
            None => return Ok(temporary(&path(locale, "shop"))),
        },
    };
    Ok(render(&app, &method, &uri, &headers, shop.listing(category.as_deref())))
}

async fn item_page(
    State(app): State<Arc<App>>, method: Method, uri: Uri, headers: HeaderMap, locale: &'static str, slug: String,
) -> Result<Response> {
    let mut c = app.pool.acquire().await?;
    let shop = Shop::load(&mut c, &app.site, locale).await?;
    let id: i64 = slug.split('-').next().and_then(|n| n.parse().ok()).unwrap_or(0);
    let open = shop.settings.get("store_enabled") == "1" && shop::public_product(&mut c, id).await?;
    let product = if open { products::find(&mut c, id, shop.settings.usd_rate()).await? } else { None };
    let Some(product) = product else { return Ok(not_found(&app, &method, &uri, &headers)) };
    // Opened under an older name: one product, one address.
    let own = shop::item_path(locale, &product);
    if uri.path() != own {
        return Ok(permanent(&with_query(&own, &uri)));
    }
    let built = shop.item(&mut c, &app.secret, &product).await?;
    Ok(render(&app, &method, &uri, &headers, built))
}

fn temporary(to: &str) -> Response {
    let mut r = StatusCode::FOUND.into_response();
    r.headers_mut().insert(LOCATION, HeaderValue::from_str(to).unwrap_or(HeaderValue::from_static("/")));
    r
}

fn render(app: &App, method: &Method, uri: &Uri, headers: &HeaderMap, built: Built) -> Response {
    let page = Page::site(built.component, built.props, with_query(uri.path(), uri)).fallback(built.fallback);
    let mut r = app.renderer.respond(method, headers, page);
    r.headers_mut().insert(CACHE_CONTROL, HeaderValue::from_static("no-cache"));
    r
}

async fn review(State(app): State<Arc<App>>, Path(product): Path<i64>, request: Request) -> Result<Response> {
    let ip = app.client_ip(&request);
    let Some(input) = json_body(request).await else { return Ok(StatusCode::BAD_REQUEST.into_response()) };
    let mut c = app.pool.acquire().await?;
    if !shop::public_product(&mut c, product).await? {
        return Ok(StatusCode::NOT_FOUND.into_response());
    }
    Ok(match reviews::submit(&mut c, &app.secret, product, &ip, &input).await {
        Ok(()) => Json(json!({ "ok": true })).into_response(),
        Err(e) => match e.public_message() {
            Some(key) => (StatusCode::UNPROCESSABLE_ENTITY, Json(json!({ "ok": false, "error": key }))).into_response(),
            None => return Err(e),
        },
    })
}

/* ---------- Forms ---------- */

async fn json_body(request: Request) -> Option<Input> {
    let bytes = axum::body::to_bytes(request.into_body(), FORM_LIMIT).await.ok()?;
    serde_json::from_slice::<Value>(&bytes).ok().filter(Value::is_object).map(Input)
}

async fn form(State(app): State<Arc<App>>, Path(kind): Path<String>, request: Request) -> Response {
    if !["message", "appointment"].contains(&kind.as_str()) {
        return StatusCode::NOT_FOUND.into_response();
    }
    let answer = |status: StatusCode, error: &str| (status, Json(json!({ "ok": false, "error": error }))).into_response();
    if !app.form_limit.allow(&app.client_ip(&request)) {
        return answer(StatusCode::TOO_MANY_REQUESTS, "general");
    }
    let Some(input) = json_body(request).await else { return answer(StatusCode::BAD_REQUEST, "general") };
    match forms::submit(&app.cfg.forms, &kind, &input).await {
        Ok(Outcome::Sent) => Json(json!({ "ok": true })).into_response(),
        Ok(Outcome::Disabled) => answer(StatusCode::SERVICE_UNAVAILABLE, "disabled"),
        Ok(Outcome::Spam) => answer(StatusCode::UNPROCESSABLE_ENTITY, "spam"),
        Ok(Outcome::Invalid) => answer(StatusCode::UNPROCESSABLE_ENTITY, "general"),
        Err(e) => {
            tracing::error!("contact form: {e:?}");
            answer(StatusCode::INTERNAL_SERVER_ERROR, "general")
        }
    }
}


/* ---------- Search engines ---------- */

async fn sitemap(State(app): State<Arc<App>>) -> Result<Response> {
    let mut c = app.pool.acquire().await?;
    let xml = shop::sitemap(&mut c, &app.site).await?;
    Ok(([(CONTENT_TYPE, "application/xml; charset=utf-8")], xml).into_response())
}

async fn robots(State(app): State<Arc<App>>) -> String {
    // /admin sends its own "noindex" header; blocking it here would hide that header from search engines.
    format!("User-agent: *\nAllow: /\n\nSitemap: {}\n", app.site.absolute("/sitemap.xml"))
}

/* ---------- Everything else ---------- */

/// Static files first, then old addresses, then the "page not found" page.
async fn fallback(State(app): State<Arc<App>>, request: Request) -> Response {
    let (method, uri, headers) = (request.method().clone(), request.uri().clone(), request.headers().clone());
    if method != Method::GET && method != Method::HEAD {
        return StatusCode::METHOD_NOT_ALLOWED.into_response();
    }
    let path = uri.path().to_owned();
    if !path.ends_with('/') {
        if let Ok(mut file) = ServeDir::new("public").oneshot(request).await
            && !matches!(file.status(), StatusCode::NOT_FOUND | StatusCode::TEMPORARY_REDIRECT)
        {
            let cache = if path.starts_with("/fonts/") { "public, max-age=31536000, immutable" } else { "public, max-age=86400" };
            file.headers_mut().insert(CACHE_CONTROL, HeaderValue::from_static(cache));
            return file.map(axum::body::Body::new).into_response();
        }
        // Published addresses end in a slash: /en/faq goes to /en/faq/.
        if !path.rsplit('/').next().unwrap_or("").contains('.') && !path.starts_with("//") {
            return permanent(&with_query(&format!("{path}/"), &uri));
        }
    }
    // Turkish lives at the root: old /tr/… links keep working.
    if let Some(rest) = path.strip_prefix("/tr/")
        && !rest.starts_with('/')
    {
        return permanent(&with_query(&format!("/{rest}"), &uri));
    }
    not_found(&app, &method, &uri, &headers)
}

/// In the language of the address the visitor tried.
fn not_found(app: &App, method: &Method, uri: &Uri, headers: &HeaderMap) -> Response {
    let locale = LOCALES[1..].iter().find(|l| uri.path().starts_with(&format!("/{l}/"))).copied().unwrap_or(LOCALES[0]);
    let page = Page::site("NotFound", app.site.static_props(locale, "not-found"), with_query(uri.path(), uri));
    app.renderer.respond(method, headers, page.status(StatusCode::NOT_FOUND))
}
