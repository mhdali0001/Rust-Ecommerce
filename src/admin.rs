//! The dashboard: its pages (GET /admin/…), its actions (POST /admin/do/{action}) and its downloads.
//!
//! Every action answers with a redirect to a page plus a message, and the page is then read fresh from the
//! database. Actions run in their own task, so a sale finishes even when the browser goes away.

use std::sync::Arc;

use axum::Router;
use axum::body::Body;
use axum::extract::{DefaultBodyLimit, FromRequest, Multipart, Path, Query, Request, State};
use axum::http::header::{CACHE_CONTROL, CONTENT_DISPOSITION, CONTENT_TYPE, HOST, LOCATION, ORIGIN, SET_COOKIE};
use axum::http::{HeaderMap, HeaderValue, Method, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use serde_json::{Map, Value, json};
use sqlx::MySqlConnection;

use crate::app::App;
use crate::auth::{self, Session};
use crate::db;
use crate::error::{Error, Result};
use crate::expenses;
use crate::export;
use crate::images;
use crate::inertia::{Page, location};
use crate::invoices::{self, Meta, profit_state};
use crate::products::{self, GIFT_OCCASIONS, MAX_EXTRA_IMAGES, Product, Uploads};
use crate::reports;
use crate::reviews;
use crate::settings::{self, Settings, locations};
use crate::stock::{self, Move};
use crate::util::{Input, n, round2};

/// A product form can carry nine phone photos.
const MAX_FORM: usize = 190 * 1024 * 1024;

pub fn router() -> Router<Arc<App>> {
    Router::new()
        .route("/admin", get(page))
        .route("/admin/", get(page))
        .route("/admin/{*path}", get(page))
        .route("/admin/login", get(page).post(login))
        .route("/admin/do/{action}", post(act))
        .route("/admin/api/products", get(product_list))
        .layer(DefaultBodyLimit::max(MAX_FORM))
}

/* ---------- Access ---------- */

struct Access {
    session: Session,
    /// Set when the session was extended.
    cookie: Option<String>,
}

/// The logged-in session, or `None`.
async fn access(app: &App, c: &mut MySqlConnection, headers: &HeaderMap) -> Result<Option<Access>> {
    let hash = auth::password_hash(c).await?;
    Ok(Session::read(headers, &app.secret, &hash).map(|session| match session.renewed() {
        Some(session) => Access { cookie: Some(session.cookie(&app.secret, &hash, app.is_https(headers))), session },
        None => Access { session, cookie: None },
    }))
}

/// Browsers never let another site send these headers, so a form on a foreign page cannot act here.
fn from_our_page(headers: &HeaderMap) -> bool {
    let custom = headers.contains_key("x-requested-with") || headers.contains_key("x-inertia");
    let same_origin = match (headers.get(ORIGIN).and_then(|v| v.to_str().ok()), headers.get(HOST).and_then(|v| v.to_str().ok())) {
        (Some(origin), Some(host)) => origin.split_once("://").is_some_and(|(_, o)| o == host),
        (None, _) => true,
        _ => false,
    };
    custom && same_origin
}

fn redirect(to: &str, cookie: Option<String>) -> Response {
    let mut r = StatusCode::SEE_OTHER.into_response();
    r.headers_mut().insert(LOCATION, HeaderValue::from_str(to).unwrap_or(HeaderValue::from_static("/admin")));
    set_cookie(&mut r, cookie);
    r
}

fn set_cookie(r: &mut Response, cookie: Option<String>) {
    if let Some(v) = cookie.and_then(|c| HeaderValue::from_str(&c).ok()) {
        r.headers_mut().append(SET_COOKIE, v);
    }
}

/// Only addresses inside the dashboard are followed.
fn safe_back(to: &str) -> String {
    let inside = to == "/admin" || to.starts_with("/admin/") || to.starts_with("/admin?");
    if inside && to.is_ascii() && !to.contains(['\r', '\n', '\\']) { to.to_owned() } else { "/admin".into() }
}

/* ---------- Login ---------- */

fn login_page(app: &App, method: &Method, headers: &HeaderMap, setup: bool, next: &str, error: Option<String>) -> Response {
    let props = json!({ "locale": "ar", "title": "الدخول إلى لوحة التحكم", "setup": setup, "next": next, "error": error });
    private(app.renderer.respond(method, headers, Page::admin("Login", props, "/admin/login")))
}

async fn login(State(app): State<Arc<App>>, request: Request) -> Result<Response> {
    let headers = request.headers().clone();
    if !from_our_page(&headers) {
        return Ok(StatusCode::FORBIDDEN.into_response());
    }
    let ip = app.client_ip(&request);
    let (input, _) = read_body(request).await?;
    let next = safe_back(&input.str("next"));
    let mut c = app.pool.acquire().await?;
    let setup = auth::password_hash(&mut c).await?.is_empty();
    let result = if setup {
        auth::set_password(&mut c, &input.str("password"), &input.str("confirm")).await.map(|_| ())
    } else {
        auth::login(&mut c, &ip, &input.str("password")).await
    };
    match result {
        Ok(()) => {
            let hash = auth::password_hash(&mut c).await?;
            let session = Session::new(input.flag("remember"));
            if setup {
                app.flashes.push(&session.id, Flash::ok("تم إنشاء كلمة المرور — أهلاً بك"));
            }
            Ok(redirect(&next, Some(session.cookie(&app.secret, &hash, app.is_https(&headers)))))
        }
        Err(Error::User(message)) => Ok(login_page(&app, &Method::POST, &headers, setup, &next, Some(message))),
        Err(e) => Err(e),
    }
}

/* ---------- Messages ---------- */

/// A message shown once on the next page.
pub struct Flash(Value);

impl Flash {
    fn new(kind: &str, message: impl Into<String>) -> Self {
        Self(json!({ "type": kind, "msg": message.into() }))
    }

    fn ok(message: impl Into<String>) -> Self {
        Self::new("ok", message)
    }

    fn info(message: impl Into<String>) -> Self {
        Self::new("info", message)
    }

    fn err(message: impl Into<String>) -> Self {
        Self::new("err", message)
    }

    fn link(mut self, href: String, text: &str) -> Self {
        self.0["link"] = json!({ "href": href, "text": text });
        self
    }

    fn undo(mut self, action: &str, id: i64) -> Self {
        self.0["undo"] = json!({ "action": action, "id": id });
        self
    }

    pub fn into_value(self) -> Value {
        self.0
    }
}

/* ---------- Actions ---------- */

/// Reads a JSON or multipart body. Repeated fields named `x[]` or `x[0]` become a list.
async fn read_body(request: Request<Body>) -> Result<(Input, Uploads)> {
    let kind = request.headers().get(CONTENT_TYPE).and_then(|v| v.to_str().ok()).unwrap_or("").to_owned();
    if !kind.starts_with("multipart/form-data") {
        let bytes = axum::body::to_bytes(request.into_body(), 2 * 1024 * 1024).await?;
        let value = if bytes.is_empty() { json!({}) } else { serde_json::from_slice(&bytes)? };
        return Ok((Input(value), Uploads::default()));
    }
    let mut form = Multipart::from_request(request, &()).await?;
    let mut map = Map::new();
    let mut uploads = Uploads::default();
    while let Some(field) = form.next_field().await? {
        let name = field.name().unwrap_or("").to_owned();
        let base = name.split('[').next().unwrap_or("").to_owned();
        if field.file_name().is_some() {
            let bytes = field.bytes().await?.to_vec();
            match base.as_str() {
                _ if bytes.is_empty() => {}
                "image" => uploads.main = Some(bytes),
                "images" => uploads.extra.push(bytes),
                _ => {}
            }
        } else {
            let value = Value::String(field.text().await?);
            if name.contains('[') {
                if let Value::Array(list) = map.entry(base).or_insert_with(|| json!([])) {
                    list.push(value);
                }
            } else {
                map.insert(name, value);
            }
        }
    }
    Ok((Input(Value::Object(map)), uploads))
}

/// Where an action goes afterwards, and what it says.
struct Done {
    to: Option<String>,
    flash: Option<Flash>,
}

fn stay(flash: Flash) -> Result<Done> {
    Ok(Done { to: None, flash: Some(flash) })
}

fn go(to: impl Into<String>, flash: Flash) -> Result<Done> {
    Ok(Done { to: Some(to.into()), flash: Some(flash) })
}

async fn act(State(app): State<Arc<App>>, Path(action): Path<String>, request: Request) -> Result<Response> {
    let headers = request.headers().clone();
    if !from_our_page(&headers) {
        return Ok(StatusCode::FORBIDDEN.into_response());
    }
    let mut c = app.pool.acquire().await?;
    let Some(access) = access(&app, &mut c, &headers).await? else { return Ok(location("/admin/login")) };
    drop(c); // Not held while a slow upload arrives.
    let (input, uploads) = read_body(request).await?;
    let back = safe_back(&input.str("_back"));

    if action == "logout" {
        return Ok(redirect("/admin/login", Some(auth::clear_cookie(app.is_https(&headers)))));
    }
    if action == "change-password" {
        let mut c = app.pool.acquire().await?;
        let (current, new, confirm) = (input.str("current_password"), input.str("new_password"), input.str("confirm_password"));
        return match auth::change_password(&mut c, &current, &new, &confirm).await {
            Ok(hash) => {
                // This browser stays in; the others are out, because their cookies were signed with the old password.
                let session = Session::new(access.session.is_remembered());
                app.flashes.push(&session.id, Flash::ok("تم تغيير كلمة المرور — وخرجت الأجهزة الأخرى"));
                Ok(redirect(&back, Some(session.cookie(&app.secret, &hash, app.is_https(&headers)))))
            }
            Err(Error::User(message)) => {
                app.flashes.push(&access.session.id, Flash::err(message));
                Ok(redirect(&back, access.cookie))
            }
            Err(e) => Err(e),
        };
    }

    let task = {
        let app = app.clone();
        tokio::spawn(async move { run(&app, &action, input, uploads).await })
    };
    let (to, flash) = match task.await? {
        Ok(done) => (done.to, done.flash),
        Err(e) => match e.public_message() {
            Some(message) => (None, Some(Flash::err(message))),
            None => {
                tracing::error!("{e:?}");
                (None, Some(Flash::err("حدث خطأ غير متوقع — لم تكتمل العملية")))
            }
        },
    };
    if let Some(flash) = flash {
        app.flashes.push(&access.session.id, flash);
    }
    Ok(redirect(to.as_deref().unwrap_or(&back), access.cookie))
}

async fn run(app: &App, action: &str, input: Input, uploads: Uploads) -> Result<Done> {
    let mut conn = app.pool.acquire().await?;
    let c = &mut *conn;
    let s = Settings::load(c).await?;
    let id = input.id("id");
    let need_id = || id.ok_or_else(|| Error::user("العنصر غير موجود"));

    match action {
        /* ---------- Stock ---------- */
        // Taking goods out with "make an invoice" is a sale.
        "move" if input.str("type") == "out" && input.flag("make_invoice") => {
            let line = json!({ "product_id": input.int("product_id"), "qty": input.int("qty"), "price": input.str("price") });
            let meta = Meta { discount: 0.0, ..Meta::from_input(&input) };
            let invoice = invoices::create(c, input.int("from_loc"), &[line], meta, s.usd_rate()).await?;
            let message = format!("تم بيع {} قطعة وإنشاء الفاتورة رقم {invoice}", input.int("qty"));
            stay(Flash::ok(message).link(format!("/admin/invoices/{invoice}"), "الفاتورة").undo("undo-sale", invoice))
        }
        "move" => {
            let (kind, note) = (input.str("type"), input.str("note"));
            let mv = Move {
                product: input.int("product_id"),
                kind: &kind,
                qty: input.int("qty"),
                from: input.id("from_loc"),
                to: input.id("to_loc"),
                note: &note,
                invoice: None,
            };
            let moved = stock::record(c, mv).await?;
            stay(match moved.id {
                Some(id) => Flash::ok(moved.message).undo("undo-move", id),
                None => Flash::info(moved.message),
            })
        }
        "undo-move" => stay(Flash::info(stock::undo(c, need_id()?).await?)),
        "undo-sale" => {
            let id = need_id()?;
            invoices::check_undo(c, id).await?;
            invoices::cancel(c, id).await?;
            stay(Flash::info(format!("تم التراجع عن البيع — أُلغيت الفاتورة رقم {id} وعادت الكمية إلى المخزون")))
        }

        /* ---------- Products ---------- */
        "save-product" => {
            products::save(c, &input, uploads, &app.uploads).await?;
            let message = if id.is_some() { "تم حفظ التعديلات" } else { "تمت إضافة المنتج" };
            go(if input.flag("again") { "/admin/products/new" } else { "/admin/products" }, Flash::ok(message))
        }
        "delete-product" => {
            let p = products::delete(c, need_id()?, &app.uploads).await?;
            let to = if p.archived_at.is_some() { "/admin/archive" } else { "/admin/products" };
            go(to, Flash::ok("تم حذف المنتج"))
        }
        "archive-product" => {
            let id = need_id()?;
            let (changed, message) = products::archive(c, id).await?;
            let flash = if changed { Flash::ok(message).undo("restore-product", id) } else { Flash::info(message) };
            // The product's own page is left, because the product is no longer in any list.
            if safe_back(&input.str("_back")).starts_with(&format!("/admin/products/{id}")) {
                return go("/admin/products", flash);
            }
            stay(flash)
        }
        "restore-product" => stay(Flash::ok(products::restore(c, need_id()?).await?)),
        "toggle-featured" => {
            let (on, message) = products::toggle_featured(c, need_id()?).await?;
            stay(if on { Flash::ok(message) } else { Flash::info(message) })
        }
        "rename-category" => {
            let (changed, message) = products::rename_category(c, &input.str("old"), &input.str("new_name")).await?;
            stay(if changed { Flash::ok(message) } else { Flash::info(message) })
        }
        "delete-category" => stay(Flash::ok(products::delete_category(c, &input.str("old")).await?)),

        /* ---------- Invoices ---------- */
        "create-invoice" => {
            let id = invoices::create(c, input.int("location_id"), &input.list("items"), Meta::from_input(&input), s.usd_rate()).await?;
            go(format!("/admin/invoices/{id}"), Flash::ok(format!("تم حفظ الفاتورة رقم {id} وإخراج البضاعة من المخزون")))
        }
        "cancel-invoice" => {
            let id = need_id()?;
            invoices::cancel(c, id).await?;
            go(format!("/admin/invoices/{id}"), Flash::ok("تم إلغاء الفاتورة وإرجاع الكميات إلى المخزون"))
        }

        /* ---------- Reviews ---------- */
        "review-approve" => {
            reviews::set_published(c, need_id()?, true).await?;
            stay(Flash::ok("نُشر التقييم — يظهر الآن في صفحة المنتج"))
        }
        "review-unpublish" => {
            reviews::set_published(c, need_id()?, false).await?;
            stay(Flash::info("أُلغي نشر التقييم وعاد إلى «بانتظار الموافقة»"))
        }
        "review-delete" => {
            reviews::delete(c, need_id()?).await?;
            stay(Flash::ok("حُذف التقييم"))
        }
        "review-approve-all" => stay(Flash::ok(format!("نُشر {} تقييم", n(reviews::publish_all(c).await? as i64)))),

        /* ---------- Expenses ---------- */
        "save-expense" => {
            expenses::save(c, &input, s.usd_rate()).await?;
            let month: String = input.str("spent_on").chars().take(7).collect();
            let message = if id.is_some() { "تم حفظ تعديل المصروف" } else { "تمت إضافة المصروف" };
            go(format!("/admin/expenses?m={month}"), Flash::ok(message))
        }
        "delete-expense" => {
            expenses::delete(c, need_id()?).await?;
            stay(Flash::ok("تم حذف المصروف"))
        }

        /* ---------- Settings ---------- */
        "save-settings" => {
            settings::save(c, &input).await?;
            stay(Flash::ok("تم حفظ الإعدادات"))
        }
        "save-usd" => stay(Flash::ok(settings::save_usd_rate(c, &s, &input.str("usd_rate")).await?)),
        "convert-costs" => {
            let count = products::convert_legacy_costs(c, s.usd_rate()).await?;
            let note = invoices::backfill_costs(c, s.usd_rate()).await?;
            stay(Flash::ok(format!("تم تحويل تكلفة {} منتج إلى الدولار بسعر الصرف الحالي{note}", n(count as i64))))
        }
        "backfill-costs" => {
            let note = invoices::backfill_costs(c, s.usd_rate()).await?;
            stay(if note.is_empty() { Flash::info("لا توجد فواتير بلا تكلفة يمكن حسابها") } else { Flash::ok(format!("تم{note}")) })
        }

        _ => Err(Error::user("عملية غير معروفة")),
    }
}

/* ---------- JSON for the page scripts ---------- */

async fn product_list(State(app): State<Arc<App>>, headers: HeaderMap) -> Result<Response> {
    let mut c = app.pool.acquire().await?;
    if access(&app, &mut c, &headers).await?.is_none() {
        return Ok(StatusCode::UNAUTHORIZED.into_response());
    }
    let rate = Settings::load(&mut c).await?.usd_rate();
    let list: Vec<Value> = products::active(&mut c, rate).await?.iter().map(products::brief).collect();
    Ok(private(axum::Json(list).into_response()))
}


/// Dashboard answers are never stored by a cache or listed by a search engine.
fn private(mut r: Response) -> Response {
    r.headers_mut().insert(CACHE_CONTROL, HeaderValue::from_static("no-store"));
    r.headers_mut().insert("x-robots-tag", HeaderValue::from_static("noindex, nofollow"));
    r
}

fn download(name: &str, kind: &'static str, body: String) -> Response {
    let mut r = body.into_response();
    r.headers_mut().insert(CONTENT_TYPE, HeaderValue::from_static(kind));
    if let Ok(v) = HeaderValue::from_str(&format!("attachment; filename=\"{name}\"")) {
        r.headers_mut().insert(CONTENT_DISPOSITION, v);
    }
    private(r)
}

enum View {
    Page(&'static str, Value),
    Download(Response),
    /// Go to another page, with a message.
    Leave(&'static str, Option<Flash>),
}

async fn page(State(app): State<Arc<App>>, Query(query): Query<Map<String, Value>>, request: Request) -> Result<Response> {
    let (headers, method) = (request.headers().clone(), request.method().clone());
    let uri = request.uri();
    let path = uri.path().trim_matches('/').to_owned();
    let url = uri.path_and_query().map_or("/admin", |p| p.as_str()).to_owned();
    let mut c = app.pool.acquire().await?;

    let access = access(&app, &mut c, &headers).await?;
    if path == "admin/login" {
        let next = safe_back(&Input(Value::Object(query)).str("next"));
        if access.is_some() {
            return Ok(redirect(&next, None));
        }
        let setup = auth::password_hash(&mut c).await?.is_empty();
        return Ok(login_page(&app, &method, &headers, setup, &next, None));
    }
    let Some(access) = access else {
        let next = if path == "admin" { String::new() } else { format!("?next={}", crate::util::encode(&url)) };
        return Ok(redirect(&format!("/admin/login{next}"), None));
    };

    let s = Settings::load(&mut c).await?;
    let segments: Vec<&str> = path.split('/').skip(1).filter(|p| !p.is_empty()).collect();
    let view = build(&app, &mut c, &s, &segments, &Input(Value::Object(query))).await?;
    let (component, mut props) = match view {
        View::Page(component, props) => (component, props),
        View::Download(r) => return Ok(r),
        View::Leave(to, flash) => {
            if let Some(flash) = flash {
                app.flashes.push(&access.session.id, flash);
            }
            return Ok(redirect(to, access.cookie));
        }
    };
    let shared = json!({
        "locale": "ar",
        "today": db::day(&mut c, 0).await?,
        "settings": s.shared(),
        "locations": locations(&mut c).await?,
        "counts": {
            "reviews": reviews::count(&mut c, "pending").await?,
            "archived": products::archived_count(&mut c).await?,
        },
        "flash": app.flashes.take(&access.session.id),
    });
    if let (Value::Object(props), Value::Object(shared)) = (&mut props, shared) {
        props.extend(shared);
    }
    let status = if component == "NotFound" { StatusCode::NOT_FOUND } else { StatusCode::OK };
    let mut r = private(app.renderer.respond(&method, &headers, Page::admin(component, props, url).status(status)));
    set_cookie(&mut r, access.cookie);
    Ok(r)
}

async fn build(app: &App, c: &mut MySqlConnection, s: &Settings, path: &[&str], q: &Input) -> Result<View> {
    let rate = s.usd_rate();
    let id = |s: &str| s.parse::<i64>().unwrap_or(0);
    Ok(match path {
        [] => View::Page("Dashboard", dashboard(c, rate).await?),

        ["products"] => {
            let rows: Vec<Value> = products::active(c, rate).await?.iter().map(admin_product).collect();
            View::Page("Products", json!({ "title": "المنتجات", "products": rows }))
        }
        ["archive"] => {
            let rows: Vec<Value> = products::archived(c, rate).await?.iter().map(admin_product).collect();
            View::Page("Archive", json!({ "title": "أرشيف المنتجات", "products": rows }))
        }
        ["categories"] => View::Page("Categories", json!({ "title": "الفئات", "categories": products::categories(c).await? })),
        ["products", "new"] => View::Page("Product", product_form(c, None).await?),
        ["products", pid] => match products::find(c, id(pid), rate).await? {
            None => View::Leave("/admin/products", Some(Flash::err("المنتج غير موجود"))),
            Some(p) => {
                let mut props = product_form(c, Some(&p)).await?;
                props["movements"] = json!(stock::list(c, &Input(json!({ "product_id": p.id })), 20).await?);
                View::Page("Product", props)
            }
        },

        ["invoices"] => {
            let rows = invoices::list(c, q, 300).await?;
            View::Page(
                "Invoices",
                json!({
                    "title": "الفواتير", "invoices": rows, "sales": reports::sales(c).await?,
                    "filters": { "q": q.str("q"), "loc": q.str("loc"), "status": q.str("status"), "from": q.str("from"), "to": q.str("to") },
                }),
            )
        }
        ["invoices", "new"] => {
            let list: Vec<Value> = products::active(c, rate).await?.iter().map(products::brief).collect();
            View::Page("InvoiceNew", json!({ "title": "فاتورة جديدة", "products": list, "product": q.int("product") }))
        }
        ["invoices", iid] => match invoices::find(c, id(iid)).await? {
            None => View::Leave("/admin/invoices", Some(Flash::err("الفاتورة غير موجودة"))),
            Some(inv) => {
                let items = invoices::items(c, inv.id).await?;
                let missing = items.iter().filter(|i| i.cost.is_none()).count() as i64;
                let cost: f64 = items.iter().filter_map(|i| i.cost.map(|v| v * i.qty as f64)).sum();
                let gross: f64 = items.iter().filter_map(|i| i.cost.map(|v| i.total - v * i.qty as f64)).sum();
                View::Page(
                    "Invoice",
                    json!({
                        "title": format!("فاتورة رقم {}", inv.id),
                        "profit": {
                            "cost": round2(cost), "value": round2(gross - inv.discount),
                            "state": profit_state(items.len() as i64 - missing, missing),
                        },
                        "shop": { "phone": s.get("shop_phone"), "address": s.get("shop_address"), "footer": s.get("invoice_footer") },
                        "invoice": inv, "items": items,
                    }),
                )
            }
        },

        ["reports"] => View::Page("Reports", report(c, q).await?),
        ["expenses"] => View::Page("Expenses", expense_page(c, q).await?),
        ["reviews"] => {
            let status = if q.str("tab") == "approved" { "approved" } else { "pending" };
            View::Page(
                "Reviews",
                json!({
                    "title": "تقييمات الزبائن", "tab": status, "reviews": reviews::list(c, status).await?,
                    "approved": reviews::count(c, "approved").await?,
                }),
            )
        }
        ["log"] => View::Page(
            "Log",
            json!({
                "title": "سجل الحركات", "movements": stock::list(c, q, 300).await?,
                "filters": { "q": q.str("q"), "type": q.str("type"), "loc": q.str("loc"), "from": q.str("from"), "to": q.str("to") },
            }),
        ),
        ["settings"] => {
            let (lines, invoices) = invoices::pending_costs(c, rate).await?;
            View::Page(
                "Settings",
                json!({
                    "title": "الإعدادات", "values": s.editable(), "categories": products::categories(c).await?,
                    "legacyCosts": products::legacy_cost_count(c).await?, "pendingCosts": { "lines": lines, "invoices": invoices },
                    "defaultWhatsapp": app.site.site()["contact"]["whatsapp"]["number"],
                }),
            )
        }


        ["export", "stock.csv"] => {
            let name = format!("stock-{}.csv", db::day(c, 0).await?);
            View::Download(download(&name, "text/csv; charset=utf-8", export::stock_csv(c).await?))
        }
        ["export", "report.csv"] => {
            let range = reports::range(c, &q.str("r")).await?;
            let name = format!("profit-{}-to-{}.csv", range.from, range.to);
            View::Download(download(&name, "text/csv; charset=utf-8", export::report_csv(c, &range).await?))
        }
        ["export", "backup.sql"] => {
            let name = format!("aromenza-backup-{}.sql", db::day(c, 0).await?);
            View::Download(download(&name, "application/sql; charset=utf-8", export::backup_sql(c).await?))
        }
        _ => View::Page("NotFound", json!({ "title": "الصفحة غير موجودة" })),
    })
}

/// A product as the dashboard lists show it.
fn admin_product(p: &Product) -> Value {
    let mut v = products::brief(p);
    v["cost_usd"] = json!(p.cost_usd);
    v["min_qty"] = p.min_qty.into();
    v["public"] = p.is_public.into();
    v["featured"] = p.featured_at.is_some().into();
    v["archived_at"] = json!(p.archived_at);
    v["full"] = json!(images::url(p.image.as_deref(), false));
    v["has_description"] = p.description.is_some().into();
    v
}

async fn dashboard(c: &mut MySqlConnection, rate: f64) -> Result<Value> {
    let list = products::active(c, rate).await?;
    let (mut q1, mut q2, mut value, mut cost, mut value_known, mut cost1, mut cost2) = (0, 0, 0.0, 0.0, 0.0, 0.0, 0.0);
    let mut cost_missing = 0;
    let mut categories: Vec<&str> = Vec::new();
    for p in &list {
        q1 += p.q1;
        q2 += p.q2;
        value += p.total as f64 * p.price;
        if p.total > 0 {
            match p.cost {
                Some(each) => {
                    cost += p.total as f64 * each;
                    value_known += p.total as f64 * p.price;
                    cost1 += p.q1 as f64 * each;
                    cost2 += p.q2 as f64 * each;
                }
                None => cost_missing += 1,
            }
        }
        if let Some(name) = p.category.as_deref().filter(|n| !n.is_empty() && !categories.contains(n)) {
            categories.push(name);
        }
    }
    let mut alerts: Vec<&Product> = list.iter().filter(|p| p.status() != "ok").collect();
    alerts.sort_by_key(|p| p.total);

    let days = reports::sales_by_day(c, 14).await?;
    let (before, week) = days.split_at(7);
    Ok(json!({
        "title": "الرئيسية",
        "stock": {
            "products": list.len(), "categories": categories.len(), "q1": q1, "q2": q2,
            "value": round2(value), "cost": round2(cost), "cost_missing": cost_missing, "cost1": round2(cost1), "cost2": round2(cost2),
            // Expected profit counts only products whose cost is known.
            "expected_profit": round2(value_known - cost),
        },
        "alerts": alerts.iter().map(|p| products::brief(p)).collect::<Vec<_>>(),
        "sales": reports::sales(c).await?,
        "week": week,
        "previousWeek": before.iter().map(|d| d.total).sum::<f64>(),
        "recent": stock::list(c, &Input(json!({})), 8).await?,
        "products": list.iter().map(admin_product).collect::<Vec<_>>(),
    }))
}

async fn product_form(c: &mut MySqlConnection, p: Option<&Product>) -> Result<Value> {
    let gallery: Vec<Value> = match p {
        Some(p) => products::extra_images(c, p.id)
            .await?
            .iter()
            .map(|i| json!({ "id": i.id, "thumb": images::url(Some(&i.file), true), "full": images::url(Some(&i.file), false) }))
            .collect(),
        None => Vec::new(),
    };
    let names: Vec<String> = products::categories(c).await?.into_iter().map(|c| c.name).collect();
    Ok(json!({
        "title": p.map_or("منتج جديد", |p| p.name.as_str()),
        "product": p.map(|p| {
            let mut v = serde_json::to_value(p).unwrap_or_default();
            v["thumb"] = json!(images::url(p.image.as_deref(), true));
            v["full"] = json!(images::url(p.image.as_deref(), false));
            v["occasions"] = json!(p.occasion_list());
            v["status"] = p.status().into();
            v["storePath"] = json!((p.is_public && p.archived_at.is_none()).then(|| crate::shop::item_path("ar", p)));
            v
        }),
        "gallery": gallery,
        "categories": names,
        "occasions": GIFT_OCCASIONS,
        "maxImages": MAX_EXTRA_IMAGES,
        "movements": [],
    }))
}

async fn report(c: &mut MySqlConnection, q: &Input) -> Result<Value> {
    let range = reports::range(c, &q.str("r")).await?;
    let months = reports::by_month(c, &range.from, &range.to).await?;
    let previous = reports::totals(&reports::by_month(c, &range.prev_from, &range.prev_to).await?);
    // Details of one month when it was picked, otherwise of the whole period.
    let selected = months.iter().find(|m| m.ym == q.str("m") && m.n > 0).map(|m| m.ym.clone());
    let (from, to) = match &selected {
        Some(ym) => {
            let first: chrono::NaiveDate = format!("{ym}-01").parse()?;
            (first.to_string(), (first + chrono::Months::new(1)).to_string())
        }
        None => (range.from.clone(), range.to.clone()),
    };
    Ok(json!({
        "title": "تقرير الأرباح",
        "totals": reports::totals(&months),
        "previous": previous,
        "years": reports::years(c).await?,
        "breakdown": reports::breakdown(c, &from, &to).await?,
        "selected": selected,
        "months": months,
        "range": range,
    }))
}

async fn expense_page(c: &mut MySqlConnection, q: &Input) -> Result<Value> {
    let today = db::day(c, 0).await?;
    let current = &today[..7];
    let picked: Option<chrono::NaiveDate> = format!("{}-01", q.str("m")).parse().ok();
    let first = match picked {
        Some(d) => d,
        None => format!("{current}-01").parse()?,
    };
    let month = |d: chrono::NaiveDate| d.format("%Y-%m").to_string();
    let (next, previous) = (first + chrono::Months::new(1), first - chrono::Months::new(1));
    let (from, to) = (first.to_string(), next.to_string());
    let category = q.str("cat");
    let editing = match q.id("edit") {
        Some(id) => expenses::find(c, id).await?,
        None => None,
    };
    Ok(json!({
        "title": "المصاريف",
        "month": { "ym": month(first), "name": reports::month_name(&month(first)), "prev": month(previous), "next": month(next), "current": current },
        "category": category,
        "expenses": expenses::list(c, &from, &to, &category).await?,
        "byCategory": expenses::by_category(c, &from, &to).await?,
        "total": expenses::total(c, &from, &to).await?,
        "previousTotal": expenses::total(c, &previous.to_string(), &from).await?,
        "categories": expenses::categories(c).await?,
        "editing": editing,
    }))
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redirects_stay_inside_the_dashboard() {
        assert_eq!(safe_back("/admin/products?q=1"), "/admin/products?q=1");
        for bad in ["", "https://evil.example", "//evil.example", "/administrator", "/admin/\r\nSet-Cookie: a=b", "/admin/\\evil"] {
            assert_eq!(safe_back(bad), "/admin", "{bad:?}");
        }
    }

    #[test]
    fn foreign_pages_cannot_send_actions() {
        let headers = |pairs: &[(&'static str, &'static str)]| {
            pairs.iter().map(|(k, v)| (k.parse().unwrap(), v.parse().unwrap())).collect::<HeaderMap>()
        };
        assert!(from_our_page(&headers(&[("host", "a.com"), ("origin", "https://a.com"), ("x-inertia", "true")])));
        assert!(!from_our_page(&headers(&[("host", "a.com"), ("origin", "https://b.com"), ("x-inertia", "true")])));
        assert!(!from_our_page(&headers(&[("host", "a.com"), ("origin", "https://a.com")])), "a plain form post");
    }
}
