//! The store: product list, category and product pages, in the site's three languages.
//!
//! Orders are sent as a WhatsApp message, so there is no checkout and no customer account here.
//! Interface texts are in content/{locale}/shop.json; product names and descriptions are shown as the
//! shop typed them in the dashboard.

use std::collections::HashMap;

use serde_json::{Value, json};
use sqlx::MySqlConnection;

use crate::db::Fetch;
use crate::error::Result;
use crate::images;
use crate::products::{self, GIFT_OCCASIONS, Product};
use crate::reviews::{self, Rating, Review};
use crate::settings::Settings;
use crate::site::{Head, LOCALES, Site, link, meta, path, str_of};
use crate::util::{encode, esc, money, slugify};

/// Where the shop delivers.
const COUNTRY: &str = "SY";
const MAX_RELATED: usize = 8;

pub fn item_path(locale: &str, p: &Product) -> String {
    let slug = slugify(&p.name);
    let sep = if slug.is_empty() { "" } else { "-" };
    format!("{}p/{}{sep}{}/", path(locale, "shop"), p.id, encode(&slug))
}

pub fn category_path(locale: &str, category: &str) -> String {
    format!("{}c/{}/", path(locale, "shop"), encode(&slugify(category)))
}

type Versions = Vec<(&'static str, String)>;

fn versions(to: impl Fn(&str) -> String) -> Versions {
    LOCALES.iter().map(|l| (*l, to(l))).collect()
}

/// Everything a store page needs before it can be built.
pub struct Shop<'a> {
    pub site: &'a Site,
    pub locale: &'static str,
    pub settings: Settings,
    /// Every public product, in store order.
    pub products: Vec<Product>,
    pub ratings: HashMap<i64, Rating>,
}

/// A page ready to be rendered: component, props and the plain HTML for the first paint.
pub struct Built {
    pub component: &'static str,
    pub props: Value,
    pub fallback: String,
}

impl<'a> Shop<'a> {
    pub async fn load(c: &mut MySqlConnection, site: &'a Site, locale: &'static str) -> Result<Self> {
        let settings = Settings::load(c).await?;
        let products = if settings.get("store_enabled") == "1" { products::public(c, &settings).await? } else { Vec::new() };
        let ratings = reviews::ratings(c).await?;
        Ok(Self { site, locale, settings, products, ratings })
    }

    fn texts(&self) -> Value {
        self.site.content(self.locale, "shop")
    }

    fn closed(&self) -> bool {
        self.settings.get("store_enabled") != "1"
    }

    /// The number orders go to: the one from the settings, or the company's own.
    fn whatsapp(&self) -> String {
        let own = self.settings.get("store_whatsapp").trim();
        if !own.is_empty() {
            return own.to_owned();
        }
        str_of(&self.site.site()["contact"]["whatsapp"]["number"]).chars().filter(char::is_ascii_digit).collect()
    }

    /// The category whose address ends in this slug.
    pub fn category(&self, slug: &str) -> Option<String> {
        self.products.iter().filter_map(|p| p.category.as_deref()).find(|c| slugify(c) == slug).map(str::to_owned)
    }

    fn price(&self, p: &Product) -> Option<String> {
        (p.price > 0.0).then(|| self.settings.money(p.price))
    }

    /// Only what a customer may see: never the cost, the stock quantity or the code.
    fn card(&self, p: &Product) -> Value {
        json!({
            "id": p.id,
            "name": p.name,
            "category": p.category,
            "price": p.price,
            "priceText": self.price(p),
            "image": images::url(p.image.as_deref(), false),
            "thumb": images::url(p.image.as_deref(), true),
            "popular": p.featured_at.is_some(),
            "status": p.status(),
            "occasions": p.occasion_list(),
            "rating": self.ratings.get(&p.id),
            "path": item_path(self.locale, p),
            "text": p.description,
        })
    }

    fn categories(&self) -> Vec<Value> {
        let mut out: Vec<(String, i64)> = Vec::new();
        for p in &self.products {
            let Some(c) = p.category.clone().filter(|c| !c.is_empty()) else { continue };
            match out.iter_mut().find(|(name, _)| *name == c) {
                Some(entry) => entry.1 += 1,
                None => out.push((c, 1)),
            }
        }
        out.sort();
        out.into_iter().map(|(name, n)| json!({ "path": category_path(self.locale, &name), "name": name, "n": n })).collect()
    }

    fn props(&self, content: Value, head: &Head, versions: &Versions) -> Value {
        let mut props = self.site.props(self.locale, "shop", content, head, versions);
        props["shop"] = json!({
            "closed": self.closed(),
            "currency": self.settings.currency(),
            "whatsapp": self.whatsapp(),
            "categories": self.categories(),
        });
        props
    }

    pub fn listing(&self, category: Option<&str>) -> Built {
        let content = self.texts();
        let list: Vec<&Product> = match category {
            Some(c) => self.products.iter().filter(|p| p.category.as_deref() == Some(c)).collect(),
            None => self.products.iter().collect(),
        };
        let versions = versions(|l| category.map_or_else(|| path(l, "shop"), |c| category_path(l, c)));
        let own = self.site.absolute(&versions.iter().find(|(l, _)| *l == self.locale).expect("own locale").1);
        let picture = category.and_then(|_| list.iter().find_map(|p| images::url(p.image.as_deref(), false)));

        let seo = |key: &str| {
            let names: Vec<&str> = list.iter().take(3).map(|p| p.name.as_str()).collect();
            fill(&content["seo"][key], &[("category", category.unwrap_or("")), ("products", &names.join("، "))])
        };
        let (title, description) = match category {
            Some(_) => (seo("categoryTitle"), seo("categoryDescription")),
            None => (str_of(&content["meta"]["title"]), str_of(&content["meta"]["description"])),
        };

        let names = &self.site.common(self.locale)["pages"];
        let mut crumbs = vec![
            (str_of(&names["home"]), self.site.absolute(&path(self.locale, "home"))),
            (str_of(&names["shop"]), self.site.absolute(&path(self.locale, "shop"))),
        ];
        if let Some(c) = category {
            crumbs.push((c.to_owned(), own.clone()));
        }
        let items: Vec<Value> = list
            .iter()
            .take(50)
            .enumerate()
            .map(|(i, p)| json!({ "@type": "ListItem", "position": i + 1, "url": self.site.absolute(&item_path(self.locale, p)), "name": p.name }))
            .collect();
        let mut structured = vec![self.site.organization(), self.site.breadcrumb(&crumbs)];
        if !items.is_empty() {
            structured.push(json!({
                "@context": "https://schema.org", "@type": "ItemList", "name": title,
                "numberOfItems": list.len(), "itemListElement": items,
            }));
        }

        let head = Head {
            brand_image: picture.is_none(),
            image: self.site.absolute(picture.as_deref().unwrap_or_else(|| self.site.default_image())),
            og_type: "website",
            versions: if self.closed() { Vec::new() } else { versions.clone() },
            extra: Vec::new(),
            structured,
            title,
            description,
        };
        let heading = category.map_or_else(|| str_of(&content["header"]["heading"]), str::to_owned);
        let links: String = list
            .iter()
            .map(|p| {
                let price = self.price(p).map(|t| format!(" — {}", esc(&t))).unwrap_or_default();
                format!("<li><a href=\"{}\" dir=\"auto\">{}</a>{price}</li>", esc(&item_path(self.locale, p)), esc(&p.name))
            })
            .collect();
        let fallback = format!("<main class=\"container\"><h1>{}</h1><p>{}</p><ul>{links}</ul></main>", esc(&heading), esc(&head.description));

        let occasions: Vec<&str> = GIFT_OCCASIONS.into_iter().filter(|o| list.iter().any(|p| p.occasion_list().contains(o))).collect();
        let mut props = self.props(content, &head, &versions);
        props["products"] = list.iter().map(|p| self.card(p)).collect();
        props["category"] = category.into();
        props["occasions"] = json!(occasions);
        Built { component: "Shop", props, fallback }
    }

    pub async fn item(&self, c: &mut MySqlConnection, secret: &str, p: &Product) -> Result<Built> {
        let content = self.texts();
        let gallery = products::gallery(c, p).await?;
        let rating = self.ratings.get(&p.id).copied();
        let reviews = if rating.is_some() { reviews::published(c, p.id).await? } else { Vec::new() };
        let versions = versions(|l| item_path(l, p));
        let own = self.site.absolute(&item_path(self.locale, p));
        let picture = images::url(p.image.as_deref(), false);

        let price = self.price(p);
        let title = fill(&content["seo"]["itemTitle"], &[("name", &p.name)]);
        let description = {
            let text = p.description.as_deref().unwrap_or("").split_whitespace().collect::<Vec<_>>().join(" ");
            let base = fill(&content["seo"]["itemDescription"], &[("name", &p.name), ("price", price.as_deref().unwrap_or("")), ("text", &text)]);
            shorten(&base, 160)
        };

        let mut extra = Vec::new();
        if p.price > 0.0 {
            extra.push(meta("property", "product:price:amount", &format!("{:.2}", p.price)));
            extra.push(meta("property", "product:price:currency", self.currency_code()));
            extra.push(meta("property", "product:availability", if p.status() == "out" { "out of stock" } else { "in stock" }));
        }
        if let Some(src) = &picture {
            extra.push(link(json!({ "rel": "preload", "as": "image", "href": src })));
        }
        let names = &self.site.common(self.locale)["pages"];
        let mut crumbs = vec![
            (str_of(&names["home"]), self.site.absolute(&path(self.locale, "home"))),
            (str_of(&names["shop"]), self.site.absolute(&path(self.locale, "shop"))),
        ];
        if let Some(c) = &p.category {
            crumbs.push((c.clone(), self.site.absolute(&category_path(self.locale, c))));
        }
        crumbs.push((p.name.clone(), own.clone()));

        let head = Head {
            brand_image: picture.is_none(),
            image: self.site.absolute(picture.as_deref().unwrap_or_else(|| self.site.default_image())),
            og_type: "product",
            versions: versions.clone(),
            extra,
            structured: vec![
                self.site.organization(),
                self.product_data(p, &own, &description, &gallery, rating, &reviews),
                self.site.breadcrumb(&crumbs),
            ],
            title,
            description,
        };
        let fallback = format!(
            "<main class=\"container\"><h1 dir=\"auto\">{}</h1>{}<p>{}</p><p dir=\"auto\">{}</p></main>",
            esc(&p.name),
            picture.as_deref().map(|s| format!("<img src=\"{s}\" alt=\"{}\" width=\"480\">", esc(&p.name))).unwrap_or_default(),
            esc(price.as_deref().unwrap_or("")),
            esc(p.description.as_deref().unwrap_or("")),
        );

        // From the same category first, then the rest in store order.
        let (same, rest): (Vec<&Product>, Vec<&Product>) =
            self.products.iter().filter(|x| x.id != p.id).partition(|x| p.category.is_some() && x.category == p.category);
        let related: Vec<Value> = same.into_iter().chain(rest).take(MAX_RELATED).map(|x| self.card(x)).collect();

        let mut props = self.props(content, &head, &versions);
        let mut item = self.card(p);
        item["brand"] = json!(p.brand);
        item["categoryPath"] = json!(p.category.as_deref().map(|c| category_path(self.locale, c)));
        item["url"] = own.into();
        item["gallery"] = gallery.iter().map(|f| json!({ "full": images::url(Some(f), false), "thumb": images::url(Some(f), true) })).collect();
        props["item"] = item;
        props["reviews"] = json!(reviews.iter().map(|r| json!({
            "id": r.id, "name": r.name, "rating": r.rating, "comment": r.comment, "date": r.created_at[..10],
        })).collect::<Vec<_>>());
        props["related"] = related.into();
        props["reviewToken"] = reviews::token(secret, p.id);
        props["policy"] = self.policy();
        Ok(Built { component: "ShopItem", props, fallback })
    }

    /// Return and delivery terms for the customer. The page puts them into words in its own language.
    fn policy(&self) -> Value {
        let s = &self.settings;
        let fee = |key: &str| s.get(key).trim().parse::<f64>().ok().map(|v| v.max(0.0));
        let (a, b) = (fee("ship_fee_min"), fee("ship_fee_max"));
        let min = s.int("ship_days_min").max(0);
        json!({
            "returnDays": s.int("return_days").max(0),
            "daysMin": min,
            "daysMax": s.int("ship_days_max").max(min),
            "feeMin": a,
            "feeMax": b,
            "feeMinText": a.map(|v| money(v, s.currency())),
            "feeMaxText": b.map(|v| money(v, s.currency())),
        })
    }

    /// ISO currency code for search engines: Syrian pound unless the shop sells in dollars or lira.
    fn currency_code(&self) -> &'static str {
        let c = self.settings.currency().to_lowercase();
        if ["$", "usd", "دولار"].iter().any(|x| c.contains(x)) {
            "USD"
        } else if ["₺", "tl", "try", "تركي"].iter().any(|x| c.contains(x)) {
            "TRY"
        } else {
            "SYP"
        }
    }

    fn product_data(&self, p: &Product, url: &str, description: &str, gallery: &[String], rating: Option<Rating>, reviews: &[Review]) -> Value {
        let brand = str_of(&self.site.site()["brand"]["name"]);
        let mut pictures: Vec<String> = gallery.iter().filter_map(|f| images::url(Some(f), false)).map(|u| self.site.absolute(&u)).collect();
        if pictures.is_empty() {
            pictures.push(self.site.absolute(self.site.default_image()));
        }
        let mut node = json!({
            "@context": "https://schema.org",
            "@type": "Product",
            "@id": format!("{url}#product"),
            "name": p.name,
            "description": description,
            "image": pictures,
            "brand": { "@type": "Brand", "name": p.brand.as_deref().filter(|b| !b.trim().is_empty()).unwrap_or(&brand) },
            "url": url,
        });
        if let Some(code) = &p.code {
            node["sku"] = code.as_str().into();
        }
        if p.price > 0.0 {
            let mut offer = json!({
                "@type": "Offer",
                "url": url,
                "price": format!("{:.2}", p.price),
                "priceCurrency": self.currency_code(),
                "availability": match p.status() {
                    "out" => "https://schema.org/OutOfStock",
                    "low" => "https://schema.org/LimitedAvailability",
                    _ => "https://schema.org/InStock",
                },
                "itemCondition": "https://schema.org/NewCondition",
                "seller": { "@type": "Organization", "name": brand },
                "hasMerchantReturnPolicy": self.return_data(),
            });
            if let Some(shipping) = self.shipping_data() {
                offer["shippingDetails"] = shipping;
            }
            node["offers"] = offer;
        }
        // Published reviews only, so search engines see the same stars as customers.
        if let Some(r) = rating.filter(|r| r.n > 0) {
            node["aggregateRating"] = json!({ "@type": "AggregateRating", "ratingValue": r.avg, "reviewCount": r.n, "bestRating": 5, "worstRating": 1 });
            node["review"] = reviews
                .iter()
                .take(5)
                .map(|r| {
                    let mut v = json!({
                        "@type": "Review",
                        "author": { "@type": "Person", "name": r.name },
                        "datePublished": r.approved_at.as_deref().unwrap_or(&r.created_at)[..10],
                        "reviewRating": { "@type": "Rating", "ratingValue": r.rating, "bestRating": 5, "worstRating": 1 },
                    });
                    if let Some(text) = &r.comment {
                        v["reviewBody"] = text.as_str().into();
                    }
                    v
                })
                .collect();
        }
        node
    }

    fn return_data(&self) -> Value {
        match self.settings.int("return_days").max(0) {
            0 => json!({
                "@type": "MerchantReturnPolicy", "applicableCountry": COUNTRY,
                "returnPolicyCategory": "https://schema.org/MerchantReturnNotPermitted",
            }),
            days => json!({
                "@type": "MerchantReturnPolicy",
                "applicableCountry": COUNTRY,
                "returnPolicyCategory": "https://schema.org/MerchantReturnFiniteReturnWindow",
                "merchantReturnDays": days,
                "returnMethod": "https://schema.org/ReturnInStore",
                "returnFees": "https://schema.org/FreeReturn",
            }),
        }
    }

    /// Google requires the fee, so nothing is sent until one is set.
    fn shipping_data(&self) -> Option<Value> {
        let policy = self.policy();
        let currency = self.currency_code();
        let rate = match (policy["feeMin"].as_f64(), policy["feeMax"].as_f64()) {
            (None, None) => return None,
            (None, Some(max)) => json!({ "@type": "MonetaryAmount", "maxValue": max, "currency": currency }),
            (Some(min), Some(max)) if min != max => {
                json!({ "@type": "MonetaryAmount", "minValue": min.min(max), "maxValue": min.max(max), "currency": currency })
            }
            (Some(fee), _) => json!({ "@type": "MonetaryAmount", "value": fee, "currency": currency }),
        };
        let (min, max) = (policy["daysMin"].as_i64()?, policy["daysMax"].as_i64()?);
        // Up to one day to prepare the parcel, the rest on the road: together the time promised to the customer.
        let handling = max.min(1);
        let transit = max - handling;
        Some(json!({
            "@type": "OfferShippingDetails",
            "shippingRate": rate,
            "shippingDestination": { "@type": "DefinedRegion", "addressCountry": COUNTRY },
            "deliveryTime": {
                "@type": "ShippingDeliveryTime",
                "handlingTime": { "@type": "QuantitativeValue", "minValue": 0, "maxValue": handling, "unitCode": "DAY" },
                "transitTime": { "@type": "QuantitativeValue", "minValue": min.min(transit), "maxValue": transit, "unitCode": "DAY" },
            },
        }))
    }
}

/// Puts values into a text: "{name} · AROMENZA". Leftover spaces and separators are tidied up.
fn fill(template: &Value, values: &[(&str, &str)]) -> String {
    let mut out = str_of(template);
    for (key, value) in values {
        out = out.replace(&format!("{{{key}}}"), value);
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn shorten(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        return s.to_owned();
    }
    let cut: String = s.chars().take(max - 1).collect();
    format!("{}…", cut.trim_end())
}

/* ---------- Sitemap ---------- */

/// Every indexable page, each with its versions in the other languages.
pub async fn sitemap(c: &mut MySqlConnection, site: &Site) -> Result<String> {
    let settings = Settings::load(c).await?;
    let mut groups: Vec<(Versions, Option<String>)> =
        crate::site::static_pages().map(|page| (versions(|l| path(l, page)), None)).collect();

    if settings.get("store_enabled") == "1" {
        let products = products::public(c, &settings).await?;
        groups.push((versions(|l| path(l, "shop")), None));
        let mut categories: Vec<&str> = products.iter().filter_map(|p| p.category.as_deref()).filter(|c| !c.is_empty()).collect();
        categories.sort_unstable();
        categories.dedup();
        groups.extend(categories.into_iter().map(|cat| (versions(|l| category_path(l, cat)), None)));
        groups.extend(products.iter().map(|p| (versions(|l| item_path(l, p)), images::url(p.image.as_deref(), false))));
    }

    let mut out = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\" \
         xmlns:xhtml=\"http://www.w3.org/1999/xhtml\" xmlns:image=\"http://www.google.com/schemas/sitemap-image/1.1\">\n",
    );
    for (versions, picture) in groups {
        let mut alternates: String = versions
            .iter()
            .map(|(l, p)| format!("<xhtml:link rel=\"alternate\" hreflang=\"{l}\" href=\"{}\"/>", esc(&site.absolute(p))))
            .collect();
        alternates += &format!("<xhtml:link rel=\"alternate\" hreflang=\"x-default\" href=\"{}\"/>", esc(&site.absolute(&versions[0].1)));
        if let Some(src) = picture {
            alternates += &format!("<image:image><image:loc>{}</image:loc></image:image>", esc(&site.absolute(&src)));
        }
        for (_, p) in &versions {
            out += &format!("<url><loc>{}</loc>{alternates}</url>\n", esc(&site.absolute(p)));
        }
    }
    Ok(out + "</urlset>\n")
}

/// The product with this id when customers may open it.
pub async fn public_product(c: &mut MySqlConnection, id: i64) -> Result<bool> {
    let found: Option<i64> =
        sqlx::query("SELECT id FROM products WHERE id = ? AND is_public = 1 AND archived_at IS NULL").bind(id).scalar(c).await?;
    Ok(found.is_some())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn texts_are_filled_and_tidied() {
        let t = json!("{name} · {price} {text} AROMENZA");
        assert_eq!(fill(&t, &[("name", "عطر"), ("price", ""), ("text", "")]), "عطر · AROMENZA");
        assert_eq!(shorten("abcdef", 4), "abc…");
        assert_eq!(shorten("abcd", 4), "abcd");
    }
}
