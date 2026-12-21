//! The AROMENZA website: its texts, addresses, SEO tags and pages in Turkish, English and Arabic.
//!
//! Texts live in content/ and are read once at startup. Page addresses always end in a slash:
//! that is how they are published in the sitemap and in existing links.

use std::collections::HashMap;
use std::path::Path;

use anyhow::Context;
use serde_json::{Value, json};

/// The first locale is the default one and lives at the root, without a prefix.
pub const LOCALES: [&str; 3] = ["tr", "en", "ar"];

/// (page key, Vue component, Turkish slug, slug in the other languages)
const PAGES: [(&str, &str, &str, &str); 10] = [
    ("home", "Home", "", ""),
    ("shop", "Shop", "magaza", "shop"),
    ("catalogs", "Catalogs", "kataloglar", "catalogs"),
    ("story", "Story", "hikayemiz", "our-story"),
    ("usage", "Usage", "kullanim", "how-to-use"),
    ("faq", "Faq", "sss", "faq"),
    ("contact", "Contact", "iletisim", "contact"),
    ("kvkk", "Legal", "kvkk", "privacy-notice"),
    ("privacy", "Legal", "gizlilik", "privacy"),
    ("cookies", "Legal", "cerez-politikasi", "cookie-policy"),
];

pub fn component(page: &str) -> &'static str {
    PAGES.iter().find(|p| p.0 == page).map_or("NotFound", |p| p.1)
}

/// Every page whose content never depends on the database.
pub fn static_pages() -> impl Iterator<Item = &'static str> {
    PAGES.iter().map(|p| p.0).filter(|p| *p != "shop")
}

/// Site path of a page, always with a trailing slash: /, /kataloglar/, /en/catalogs/
pub fn path(locale: &str, page: &str) -> String {
    let slug = PAGES.iter().find(|p| p.0 == page).map_or("", |p| if locale == LOCALES[0] { p.2 } else { p.3 });
    let prefix = if locale == LOCALES[0] { "" } else { locale };
    match (prefix, slug) {
        ("", "") => "/".into(),
        ("", s) | (s, "") => format!("/{s}/"),
        (l, s) => format!("/{l}/{s}/"),
    }
}

pub struct Site {
    files: HashMap<String, Value>,
    url: String,
    pub forms_enabled: bool,
}

/// One tag of the page head. The browser swaps these on client-side visits: see frontend/js/lib/head.js.
pub type Tag = Value;

pub fn meta(key: &str, name: &str, content: &str) -> Tag {
    json!({ "tag": "meta", "attrs": { key: name, "content": content } })
}

pub fn link(attrs: Value) -> Tag {
    json!({ "tag": "link", "attrs": attrs })
}

pub fn json_ld(data: &Value) -> Tag {
    // "<" must not appear inside a script tag.
    let text = data.to_string().replace('<', "\\u003C").replace('>', "\\u003E").replace('&', "\\u0026");
    json!({ "tag": "script", "attrs": { "type": "application/ld+json" }, "text": text })
}

/// What a page says about itself in the head.
pub struct Head {
    pub title: String,
    pub description: String,
    /// Absolute address of the share picture.
    pub image: String,
    /// The share picture is one of ours, 1200×630.
    pub brand_image: bool,
    pub og_type: &'static str,
    /// (locale, site path) of this page in every language. Empty for pages that must not be indexed.
    pub versions: Vec<(&'static str, String)>,
    pub extra: Vec<Tag>,
    pub structured: Vec<Value>,
}

impl Site {
    pub fn load(dir: &Path, url: &str, forms_enabled: bool) -> anyhow::Result<Self> {
        let mut names = vec!["site".to_owned(), "stores".into(), "catalogs".into()];
        names.extend(["kvkk", "privacy", "cookies"].map(|p| format!("legal/{p}")));
        for locale in LOCALES {
            names.extend(["common", "not-found"].map(|p| format!("{locale}/{p}")));
            names.extend(PAGES.iter().filter(|p| p.1 != "Legal").map(|p| format!("{locale}/{}", p.0)));
        }
        let mut files = HashMap::new();
        for name in names {
            let file = dir.join(format!("{name}.json"));
            let text = std::fs::read_to_string(&file).with_context(|| format!("cannot read {}", file.display()))?;
            files.insert(name, serde_json::from_str(&text).with_context(|| format!("{} is not valid JSON", file.display()))?);
        }
        Ok(Self { files, url: url.to_owned(), forms_enabled })
    }

    fn file(&self, name: &str) -> &Value {
        &self.files[name]
    }

    pub fn site(&self) -> &Value {
        self.file("site")
    }

    pub fn common(&self, locale: &str) -> &Value {
        self.file(&format!("{locale}/common"))
    }

    pub fn absolute(&self, path: &str) -> String {
        format!("{}{path}", self.url)
    }

    /// Texts of a page. Legal documents exist in Turkish only; just their meta tags are translated.
    pub fn content(&self, locale: &str, page: &str) -> Value {
        if component(page) != "Legal" {
            return self.file(&format!("{locale}/{page}")).clone();
        }
        let mut out = json!({ "meta": self.common(locale)["legal"]["meta"][page] });
        let document = self.file(&format!("legal/{page}")).as_object().cloned().unwrap_or_default();
        out.as_object_mut().expect("an object").extend(document);
        out
    }

    /// The props every public page needs. `versions` is the same page in the other languages.
    pub fn props(&self, locale: &str, page: &str, content: Value, head: &Head, versions: &[(&'static str, String)]) -> Value {
        let languages = &self.site()["languages"];
        let paths: serde_json::Map<String, Value> = PAGES.iter().map(|p| (p.0.to_owned(), path(locale, p.0).into())).collect();
        let alternates: Vec<Value> = LOCALES
            .iter()
            .map(|l| {
                let to = versions.iter().find(|(v, _)| v == l).map_or_else(|| path(l, "home"), |(_, p)| p.clone());
                json!({ "locale": l, "path": to, "short": languages[l]["short"], "name": languages[l]["name"] })
            })
            .collect();
        json!({
            "locale": locale,
            "pageKey": page,
            "content": content,
            "seo": self.seo(locale, head),
            "common": self.common(locale),
            "site": self.site(),
            "stores": self.file("stores"),
            "paths": paths,
            "alternates": alternates,
        })
    }

    /// Props of a page that needs no database: everything except the store.
    pub fn static_props(&self, locale: &'static str, page: &'static str) -> Value {
        let content = self.content(locale, page);
        let indexable = page != "not-found";
        let versions: Vec<_> = if indexable { LOCALES.iter().map(|l| (*l, path(l, page))).collect() } else { Vec::new() };
        let head = Head {
            title: str_of(&content["meta"]["title"]),
            description: str_of(&content["meta"]["description"]),
            image: self.absolute(content["meta"]["ogImage"].as_str().unwrap_or_else(|| self.default_image())),
            brand_image: true,
            og_type: "website",
            structured: self.structured(locale, page, &content),
            versions: versions.clone(),
            extra: Vec::new(),
        };
        let mut props = self.props(locale, page, content, &head, &versions);
        if ["home", "catalogs", "contact"].contains(&page) {
            props["catalogs"] = self.file("catalogs")["catalogs"].clone();
        }
        if page == "contact" {
            props["formsEnabled"] = self.forms_enabled.into();
        }
        props
    }

    pub fn default_image(&self) -> &str {
        self.site()["brand"]["defaultOgImage"].as_str().unwrap_or("/og-image.jpg")
    }

    fn seo(&self, locale: &str, h: &Head) -> Value {
        let site = self.site();
        let own = h.versions.iter().find(|(l, _)| *l == locale).map(|(_, p)| self.absolute(p));
        let og_locale = |l: &str| str_of(&site["languages"][l]["ogLocale"]);

        let mut tags = vec![meta("name", "description", &h.description)];
        if own.is_none() {
            tags.push(meta("name", "robots", "noindex"));
        }
        tags.push(meta("property", "og:type", h.og_type));
        tags.push(meta("property", "og:site_name", &str_of(&site["brand"]["name"])));
        tags.push(meta("property", "og:title", &h.title));
        tags.push(meta("property", "og:description", &h.description));
        if let Some(url) = &own {
            tags.push(meta("property", "og:url", url));
        }
        tags.push(meta("property", "og:locale", &og_locale(locale)));
        tags.push(meta("property", "og:image", &h.image));
        if h.brand_image {
            tags.push(meta("property", "og:image:width", "1200"));
            tags.push(meta("property", "og:image:height", "630"));
        }
        tags.push(meta("name", "twitter:card", if h.brand_image { "summary_large_image" } else { "summary" }));
        tags.push(meta("name", "twitter:title", &h.title));
        tags.push(meta("name", "twitter:description", &h.description));
        tags.push(meta("name", "twitter:image", &h.image));
        if let Some(url) = &own {
            tags.extend(h.versions.iter().filter(|(l, _)| *l != locale).map(|(l, _)| meta("property", "og:locale:alternate", &og_locale(l))));
            tags.push(link(json!({ "rel": "canonical", "href": url })));
            tags.extend(
                h.versions.iter().map(|(l, p)| link(json!({ "rel": "alternate", "hreflang": l, "href": self.absolute(p) }))),
            );
            tags.push(link(json!({ "rel": "alternate", "hreflang": "x-default", "href": self.absolute(&h.versions[0].1) })));
        }
        let font = if locale == "ar" { "/fonts/readex-pro-arabic-400.woff2" } else { "/fonts/lexend-latin-400.woff2" };
        tags.push(link(json!({ "rel": "preload", "as": "font", "type": "font/woff2", "href": font, "crossorigin": "" })));
        tags.extend(h.extra.iter().cloned());
        tags.extend(h.structured.iter().map(json_ld));
        json!({ "title": h.title, "tags": tags })
    }

    /// The company, as every page describes it to search engines.
    pub fn organization(&self) -> Value {
        let site = self.site();
        let contact = &site["contact"];
        let mut same_as: Vec<Value> = self.file("stores")["stores"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|s| s["status"] != "soon" && s["baseUrl"].is_string())
            .map(|s| s["baseUrl"].clone())
            .collect();
        same_as.extend([contact["instagram"].clone(), contact["tiktok"].clone()]);
        let phone: String = str_of(&contact["whatsapp"]["number"]).chars().filter(|c| c.is_ascii_digit() || *c == '+').collect();
        json!({
            "@context": "https://schema.org",
            "@type": "Organization",
            "name": site["brand"]["name"],
            "url": self.absolute("/"),
            "logo": self.absolute(&str_of(&site["brand"]["logo"])),
            "email": contact["emails"]["info"],
            "contactPoint": {
                "@type": "ContactPoint",
                "contactType": "customer service",
                "email": contact["emails"]["info"],
                "telephone": phone,
            },
            "sameAs": same_as,
        })
    }

    pub fn breadcrumb(&self, items: &[(String, String)]) -> Value {
        let list: Vec<Value> = items
            .iter()
            .enumerate()
            .map(|(i, (name, url))| json!({ "@type": "ListItem", "position": i + 1, "name": name, "item": url }))
            .collect();
        json!({ "@context": "https://schema.org", "@type": "BreadcrumbList", "itemListElement": list })
    }

    fn structured(&self, locale: &str, page: &str, content: &Value) -> Vec<Value> {
        let mut data = vec![self.organization()];
        let url = self.absolute(&path(locale, page));
        let names = &self.common(locale)["pages"];
        if page == "home" {
            data.push(json!({
                "@context": "https://schema.org", "@type": "WebSite",
                "name": self.site()["brand"]["name"], "url": url, "inLanguage": locale,
            }));
        } else if page != "not-found" {
            data.push(self.breadcrumb(&[
                (str_of(&names["home"]), self.absolute(&path(locale, "home"))),
                (str_of(&names[page]), url),
            ]));
        }
        if page == "faq" {
            let questions: Vec<Value> = content["groups"]
                .as_array()
                .into_iter()
                .flatten()
                .flat_map(|g| g["items"].as_array().into_iter().flatten())
                .map(|i| json!({ "@type": "Question", "name": i["q"], "acceptedAnswer": { "@type": "Answer", "text": i["a"] } }))
                .collect();
            data.push(json!({ "@context": "https://schema.org", "@type": "FAQPage", "inLanguage": locale, "mainEntity": questions }));
        }
        data
    }
}

pub fn str_of(v: &Value) -> String {
    v.as_str().unwrap_or("").to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn page_addresses() {
        assert_eq!(path("tr", "home"), "/");
        assert_eq!(path("ar", "home"), "/ar/");
        assert_eq!(path("tr", "faq"), "/sss/");
        assert_eq!(path("en", "shop"), "/en/shop/");
        assert_eq!(component("privacy"), "Legal");
        assert_eq!(component("not-found"), "NotFound");
    }

    #[test]
    fn every_page_has_its_texts_and_tags() {
        let site = Site::load(Path::new("content"), "https://aromenza.com", false).unwrap();
        for locale in LOCALES {
            for page in static_pages() {
                let props = site.static_props(locale, page);
                assert!(!props["seo"]["title"].as_str().unwrap().is_empty(), "{locale}/{page} has no title");
                let tags = props["seo"]["tags"].as_array().unwrap();
                let canonical = tags.iter().find(|t| t["attrs"]["rel"] == "canonical").unwrap();
                assert_eq!(canonical["attrs"]["href"], format!("https://aromenza.com{}", path(locale, page)));
                assert_eq!(props["common"]["nav"]["shop"].as_str().map(str::is_empty), Some(false), "{locale} has no store link text");
            }
        }
        let missing = site.static_props("tr", "not-found");
        assert!(missing["seo"]["tags"].as_array().unwrap().iter().any(|t| t["attrs"]["content"] == "noindex"));
    }

    #[test]
    fn structured_data_cannot_close_its_script_tag() {
        let tag = json_ld(&json!({ "name": "</script><script>alert(1)" }));
        assert!(!tag["text"].as_str().unwrap().contains('<'));
    }
}
