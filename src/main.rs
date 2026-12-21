//! AROMENZA: website, store and dashboard.
//!
//!     aromenza                          run the server
//!     aromenza prerender                render the website's fixed pages to HTML (needs Node, after `npm run build`)
//!     aromenza import <db> <pictures>   copy the Lava shop's data into this shop's empty database

mod admin;
mod app;
mod auth;
mod config;
mod db;
mod error;
mod expenses;
mod export;
mod forms;
mod images;
mod import;
mod inertia;
mod invoices;
mod products;
mod reports;
mod reviews;
mod settings;
mod shop;
mod site;
mod stock;
mod util;
mod web;

use std::io::Write;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Arc;

use anyhow::{Context, bail, ensure};
use serde_json::Value;

use crate::app::{App, Flashes, Limiter};
use crate::config::Config;
use crate::inertia::{Page, Renderer, prerender_dir, prerender_key};
use crate::site::{LOCALES, Site, component, path, static_pages};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .init();

    let cfg = Config::from_env()?;
    let root = PathBuf::from(".");
    ensure!(root.join("content/site.json").exists(), "run this from the project folder (the one with content/ and public/)");
    let site = Site::load(&root.join("content"), &cfg.site_url, cfg.forms.enabled)?;

    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        [] | ["serve"] => serve(cfg, site, &root).await,
        ["prerender"] => prerender(&cfg, &site, &root),
        ["import", source, pictures] => {
            let pool = db::connect(&cfg.db).await?;
            import::run(&pool, &cfg.db.name, source, Path::new(pictures), &root.join("uploads/products")).await
        }
        _ => bail!("unknown command. Use: aromenza [serve | prerender | import <database> <pictures folder>]"),
    }
}

async fn serve(cfg: Config, site: Site, root: &Path) -> anyhow::Result<()> {
    let renderer = Renderer::load(root, &cfg)?;
    if renderer.prerendered_count() == 0 {
        tracing::warn!("no prerendered pages: run `aromenza prerender` after building the frontend");
    }
    let pool = db::connect(&cfg.db).await?;
    let secret = settings::app_secret(&mut *pool.acquire().await?).await.map_err(|e| anyhow::anyhow!("{e}"))?;
    let bind = cfg.bind.clone();
    let app = Arc::new(App {
        site,
        renderer,
        pool,
        secret,
        uploads: root.join("uploads/products"),
        flashes: Flashes::default(),
        form_limit: Limiter::new(5),
        cfg,
    });
    let listener = tokio::net::TcpListener::bind(&bind).await.with_context(|| format!("cannot listen on {bind}"))?;
    tracing::info!("listening on http://{bind}");
    axum::serve(listener, web::router(app, root).into_make_service_with_connect_info::<SocketAddr>())
        .with_graceful_shutdown(shutdown())
        .await?;
    Ok(())
}

async fn shutdown() {
    let ctrl_c = async { tokio::signal::ctrl_c().await.ok() };
    #[cfg(unix)]
    {
        let mut term = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()).expect("signal handler");
        tokio::select! { _ = ctrl_c => {}, _ = term.recv() => {} }
    }
    #[cfg(not(unix))]
    ctrl_c.await;
}

/// Renders every fixed page with Node once, so the server itself needs no Node process.
fn prerender(cfg: &Config, site: &Site, root: &Path) -> anyhow::Result<()> {
    let renderer = Renderer::load(root, cfg)?;
    let mut objects: Vec<Value> = Vec::new();
    for locale in LOCALES {
        for page in static_pages() {
            objects.push(renderer.object(&Page::site(component(page), site.static_props(locale, page), path(locale, page))));
        }
        objects.push(renderer.object(&Page::site("NotFound", site.static_props(locale, "not-found"), "/404/")));
    }

    let mut node = Command::new("node")
        .arg("storage/ssr/ssr.js")
        .current_dir(root)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .context("could not start node")?;
    let mut stdin = node.stdin.take().context("node has no input")?;
    let input = serde_json::to_vec(&objects)?;
    let writer = std::thread::spawn(move || stdin.write_all(&input));
    let output = node.wait_with_output()?;
    ensure!(output.status.success(), "rendering failed: run `npm run build` first");
    writer.join().expect("writer thread")?;
    let html: Vec<String> = serde_json::from_slice(&output.stdout)?;
    ensure!(html.len() == objects.len(), "the renderer returned {} pages instead of {}", html.len(), objects.len());

    let dir = prerender_dir(root);
    std::fs::create_dir_all(&dir)?;
    for old in std::fs::read_dir(&dir)?.flatten().filter(|f| f.path().extension().is_some_and(|e| e == "html")) {
        std::fs::remove_file(old.path())?;
    }
    for (object, html) in objects.iter().zip(&html) {
        std::fs::write(dir.join(format!("{}.html", prerender_key(object))), html)?;
    }
    println!("{} pages prerendered.", objects.len());
    Ok(())
}
