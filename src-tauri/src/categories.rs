use std::collections::{HashMap, HashSet, VecDeque};

use serde::{Deserialize, Serialize};

const FETCH_BATCH: usize = 8;

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DelcampeListingHint {
    #[serde(default)]
    pub category_id: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EbayCategory {
    pub id: String,
    pub en: String,
    pub it: String,
}

fn delcampe_lang(locale: &str) -> &'static str {
    if locale.to_ascii_lowercase().starts_with("it") {
        "it"
    } else {
        "en_GB"
    }
}

/// `GET /{it|en_GB}/category-search-id?id=` — JSON-encoded HTML table of `#id` + path.
pub fn delcampe_search_url(id: &str, locale: &str) -> String {
    format!(
        "https://www.delcampe.net/{}/category-search-id?id={}",
        delcampe_lang(locale),
        id.trim()
    )
}

/// Official File Exchange category list for the marketplace (leaf IDs + path).
pub fn ebay_category_ids_url(marketplace: &str) -> String {
    let code = match marketplace.to_ascii_uppercase().as_str() {
        "IT" => "IT",
        "UK" => "UK",
        "DE" => "DE",
        "FR" => "FR",
        _ => "US",
    };
    format!("https://pics.ebay.com/aw/pics/pdf/us/file_exchange/CategoryIDs-{code}.csv")
}

fn clean_text(value: &str) -> String {
    value.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn strip_tags(raw: &str) -> String {
    let mut out = String::new();
    let mut in_tag = false;
    for c in raw.chars() {
        if c == '<' {
            in_tag = true;
            continue;
        }
        if c == '>' {
            in_tag = false;
            continue;
        }
        if !in_tag {
            out.push(c);
        }
    }
    clean_text(
        &out.replace("&nbsp;", " ")
            .replace("&quot;", "\"")
            .replace("&#39;", "'")
            .replace("&gt;", ">")
            .replace("&lt;", "<")
            .replace("&amp;", "&"),
    )
}

fn unwrap_delcampe_search_body(body: &str) -> String {
    let trimmed = body.trim();
    if trimmed.starts_with('"') {
        serde_json::from_str::<String>(trimmed).unwrap_or_else(|_| body.to_string())
    } else {
        body.to_string()
    }
}

/// Parse `category-search-id` JSON (a quoted HTML fragment) into id → breadcrumb.
pub fn parse_delcampe_search(body: &str) -> HashMap<String, String> {
    let html = unwrap_delcampe_search_body(body);
    let mut map = HashMap::new();
    let mut from = 0;
    while let Some(rel) = html[from..].find('#') {
        let at = from + rel;
        from = at + 1;
        let digits: String = html[from..]
            .chars()
            .take_while(|c| c.is_ascii_digit())
            .collect();
        if digits.len() < 2 {
            continue;
        }
        from += digits.len();
        let after = html.get(at..).unwrap_or("");
        let Some(end_li) = after.find("</li>") else {
            continue;
        };
        let rest = after.get(end_li + 5..).unwrap_or("");
        let Some(next_li) = rest.find("<li") else {
            continue;
        };
        let inner = rest[next_li..].split("</li>").next().unwrap_or("");
        let path = strip_tags(inner);
        if path.is_empty() {
            continue;
        }
        map.insert(digits, path);
    }
    map
}

pub struct DelcampeCrawl {
    needed: HashSet<String>,
    map: HashMap<String, String>,
    queue: VecDeque<String>,
    seen: HashSet<String>,
}

impl DelcampeCrawl {
    pub fn new(ids: impl IntoIterator<Item = String>, locale: &str) -> Self {
        let needed: HashSet<String> = ids
            .into_iter()
            .map(|id| id.trim().to_string())
            .filter(|id| !id.is_empty())
            .collect();
        let mut ids: Vec<String> = needed.iter().cloned().collect();
        ids.sort();
        let mut queue = VecDeque::new();
        for id in &ids {
            queue.push_back(delcampe_search_url(id, locale));
        }
        Self {
            needed,
            map: HashMap::new(),
            queue,
            seen: HashSet::new(),
        }
    }

    pub fn from_listings(hints: impl IntoIterator<Item = DelcampeListingHint>, locale: &str) -> Self {
        Self::new(hints.into_iter().map(|h| h.category_id), locale)
    }

    fn missing(&self) -> bool {
        self.needed.iter().any(|id| !self.map.contains_key(id))
    }

    pub fn next_url(&mut self) -> Option<String> {
        if self.needed.is_empty() || !self.missing() {
            return None;
        }
        while let Some(url) = self.queue.pop_front() {
            if self.seen.contains(&url) {
                continue;
            }
            self.seen.insert(url.clone());
            return Some(url);
        }
        None
    }

    pub fn add_page(&mut self, _url: &str, body: &str) {
        if body.is_empty() {
            return;
        }
        self.map.extend(parse_delcampe_search(body));
    }

    pub fn names(&self) -> &HashMap<String, String> {
        &self.map
    }

    pub fn into_names(self) -> HashMap<String, String> {
        self.map
    }
}

fn run_delcampe_crawl<F>(mut crawl: DelcampeCrawl, fetch: F) -> Result<HashMap<String, String>, String>
where
    F: Fn(&str) -> Result<String, String> + Sync,
{
    let mut last_err: Option<String> = None;
    loop {
        let mut batch = Vec::new();
        while batch.len() < FETCH_BATCH {
            match crawl.next_url() {
                Some(url) => batch.push(url),
                None => break,
            }
        }
        if batch.is_empty() {
            break;
        }
        let results = fetch_batch(&batch, &fetch);
        for (url, result) in results {
            match result {
                Ok(html) => crawl.add_page(&url, &html),
                Err(err) => last_err = Some(err),
            }
        }
    }
    let names = crawl.into_names();
    if names.is_empty() {
        if let Some(err) = last_err {
            return Err(err);
        }
    }
    Ok(names)
}

pub fn resolve_delcampe_names<F>(
    ids: &[String],
    locale: &str,
    fetch: F,
) -> Result<HashMap<String, String>, String>
where
    F: Fn(&str) -> Result<String, String> + Sync,
{
    run_delcampe_crawl(DelcampeCrawl::new(ids.iter().cloned(), locale), fetch)
}

pub fn resolve_delcampe_listings<F>(
    hints: &[DelcampeListingHint],
    locale: &str,
    fetch: F,
) -> Result<HashMap<String, String>, String>
where
    F: Fn(&str) -> Result<String, String> + Sync,
{
    run_delcampe_crawl(DelcampeCrawl::from_listings(hints.iter().cloned(), locale), fetch)
}

fn fetch_batch<F>(urls: &[String], fetch: &F) -> Vec<(String, Result<String, String>)>
where
    F: Fn(&str) -> Result<String, String> + Sync,
{
    if urls.len() <= 1 {
        return urls.iter().map(|url| (url.clone(), fetch(url))).collect();
    }
    std::thread::scope(|scope| {
        urls.iter()
            .map(|url| scope.spawn(|| (url.clone(), fetch(url))))
            .collect::<Vec<_>>()
            .into_iter()
            .map(|handle| handle.join().expect("fetch thread"))
            .collect()
    })
}

pub fn sort_ebay_categories(rows: &mut [EbayCategory], locale: &str) {
    let it = locale.to_ascii_lowercase().starts_with("it");
    rows.sort_by(|a, b| {
        let la = if it { a.it.as_str() } else { a.en.as_str() };
        let lb = if it { b.it.as_str() } else { b.en.as_str() };
        la.to_lowercase().cmp(&lb.to_lowercase())
    });
}

/// Parse File Exchange `CategoryIDs-*.csv` (`CategoryID,Category Path`).
pub fn parse_ebay_category_ids_csv(text: &str) -> Vec<EbayCategory> {
    let text = text.trim_start_matches('\u{feff}');
    let mut reader = csv::ReaderBuilder::new()
        .flexible(true)
        .trim(csv::Trim::All)
        .from_reader(text.as_bytes());
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    for rec in reader.records().flatten() {
        let id = rec.get(0).unwrap_or("").trim();
        let path = rec.get(1).unwrap_or("").trim();
        if id.is_empty() || !id.chars().all(|c| c.is_ascii_digit()) || path.is_empty() {
            continue;
        }
        if !seen.insert(id.to_string()) {
            continue;
        }
        out.push(EbayCategory {
            id: id.to_string(),
            en: path.to_string(),
            it: path.to_string(),
        });
    }
    out
}

pub struct EbayLoader {
    cats: Vec<EbayCategory>,
    queue: VecDeque<String>,
}

impl EbayLoader {
    pub fn new(marketplace: &str) -> Self {
        let mut queue = VecDeque::new();
        queue.push_back(ebay_category_ids_url(marketplace));
        Self {
            cats: Vec::new(),
            queue,
        }
    }

    pub fn next_url(&mut self) -> Option<String> {
        self.queue.pop_front()
    }

    pub fn add_page(&mut self, _url: &str, body: &str) {
        if body.is_empty() {
            return;
        }
        self.cats = parse_ebay_category_ids_csv(body);
    }

    pub fn into_categories(mut self, locale: &str) -> Vec<EbayCategory> {
        sort_ebay_categories(&mut self.cats, locale);
        self.cats
    }

    pub fn categories(&self) -> &[EbayCategory] {
        &self.cats
    }
}

pub fn load_ebay_tree<F>(marketplace: &str, locale: &str, fetch: F) -> Result<Vec<EbayCategory>, String>
where
    F: Fn(&str) -> Result<String, String> + Sync,
{
    let mut loader = EbayLoader::new(marketplace);
    let mut last_err: Option<String> = None;
    loop {
        let mut batch = Vec::new();
        while batch.len() < FETCH_BATCH {
            match loader.next_url() {
                Some(url) => batch.push(url),
                None => break,
            }
        }
        if batch.is_empty() {
            break;
        }
        let results = fetch_batch(&batch, &fetch);
        for (url, result) in results {
            match result {
                Ok(html) => loader.add_page(&url, &html),
                Err(err) => last_err = Some(err),
            }
        }
    }
    let cats = loader.into_categories(locale);
    if cats.is_empty() {
        if let Some(err) = last_err {
            return Err(err);
        }
    }
    Ok(cats)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(feature = "desktop")]
    use std::collections::HashSet;

    const SEARCH_22058: &str = include_str!("../tests/fixtures/categories/delcampe-search-22058.json");
    const SEARCH_22058_EN: &str =
        include_str!("../tests/fixtures/categories/delcampe-search-22058-en.json");
    const SEARCH_9434: &str = include_str!("../tests/fixtures/categories/delcampe-search-9434.json");
    const SEARCH_9481: &str = include_str!("../tests/fixtures/categories/delcampe-search-9481.json");
    const SEARCH_EMPTY: &str = include_str!("../tests/fixtures/categories/delcampe-search-empty.json");
    const EBAY_IDS_IT: &str = include_str!("../tests/fixtures/categories/ebay-category-ids-it.csv");
    const EBAY_IDS_US: &str = include_str!("../tests/fixtures/categories/ebay-category-ids-us.csv");

    fn search_fixture_for(url: &str) -> Option<&'static str> {
        let id = url.split("id=").nth(1)?.split('&').next()?;
        match id {
            "22058" => Some(SEARCH_22058),
            "9434" => Some(SEARCH_9434),
            "9481" => Some(SEARCH_9481),
            _ => Some(SEARCH_EMPTY),
        }
    }

    #[test]
    fn delcampe_search_url_matches_live_api() {
        assert_eq!(
            delcampe_search_url("22058", "it"),
            "https://www.delcampe.net/it/category-search-id?id=22058"
        );
        assert_eq!(
            delcampe_search_url("22058", "en"),
            "https://www.delcampe.net/en_GB/category-search-id?id=22058"
        );
    }

    #[test]
    fn parses_category_search_id_json_for_22058() {
        let map = parse_delcampe_search(SEARCH_22058);
        let name = map.get("22058").expect("22058");
        assert!(name.contains("Cartoline"), "{name}");
        assert!(name.contains("Illustratori"), "{name}");
        assert!(name.contains(" > "), "{name}");
        assert!(name.contains("Altri & non classificati"), "{name}");
        assert!(!name.contains("&gt;"), "{name}");
        assert!(!name.contains("&amp;"), "{name}");
    }

    #[test]
    fn parses_category_search_id_english() {
        let map = parse_delcampe_search(SEARCH_22058_EN);
        let name = map.get("22058").expect("22058 en");
        assert!(name.contains("Postcards"), "{name}");
        assert!(name.contains("Illustrators"), "{name}");
    }

    #[test]
    fn parses_category_search_id_for_ongoing_csv_ids() {
        let map_9434 = parse_delcampe_search(SEARCH_9434);
        let bari = map_9434.get("9434").expect("9434");
        assert!(bari.contains("Cartoline"), "{bari}");
        assert!(bari.contains("Puglia"), "{bari}");
        assert!(bari.contains("Bari"), "{bari}");

        let map_9481 = parse_delcampe_search(SEARCH_9481);
        let perugia = map_9481.get("9481").expect("9481");
        assert!(perugia.contains("Umbria"), "{perugia}");
        assert!(perugia.contains("Perugia"), "{perugia}");

        let empty = parse_delcampe_search(SEARCH_EMPTY);
        assert!(empty.is_empty(), "{empty:?}");
    }

    #[test]
    fn resolve_uses_category_search_id_without_crawling() {
        let fetched = std::sync::Mutex::new(Vec::new());
        let map = resolve_delcampe_names(&["9434".into(), "9481".into(), "22058".into()], "it", |url| {
            fetched.lock().unwrap().push(url.to_string());
            search_fixture_for(url)
                .map(str::to_string)
                .ok_or_else(|| format!("unexpected fetch {url}"))
        })
        .unwrap();
        let urls = fetched.lock().unwrap().clone();
        assert!(
            urls.iter().all(|u| u.contains("category-search-id")),
            "should only hit category-search-id, got {urls:?}"
        );
        assert_eq!(urls.len(), 3, "{urls:?}");
        assert!(map["9434"].contains("Bari"), "{}", map["9434"]);
        assert!(map["9481"].contains("Perugia"), "{}", map["9481"]);
        assert!(map["22058"].contains("Illustratori"), "{}", map["22058"]);
    }

    #[test]
    fn ongoing_csv_ids_resolve_from_search_fixtures() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/ongoing.csv");
        let preview = crate::converter::parse_delcampe_file(&path, crate::i18n::Lang::It)
            .expect("parse ongoing.csv");
        let hints: Vec<DelcampeListingHint> = preview
            .listings
            .iter()
            .map(|row| DelcampeListingHint {
                category_id: row.category_id.clone(),
            })
            .collect();
        let map = resolve_delcampe_listings(&hints, "it", |url| {
            search_fixture_for(url)
                .map(str::to_string)
                .ok_or_else(|| format!("unexpected fetch {url}"))
        })
        .unwrap();
        assert!(map["9434"].contains("Bari"));
        assert!(map["9481"].contains("Perugia"));
        assert!(map["22058"].contains("Illustratori"));
    }

    #[test]
    fn ebay_category_ids_url_follows_marketplace() {
        assert_eq!(
            ebay_category_ids_url("IT"),
            "https://pics.ebay.com/aw/pics/pdf/us/file_exchange/CategoryIDs-IT.csv"
        );
        assert_eq!(
            ebay_category_ids_url("US"),
            "https://pics.ebay.com/aw/pics/pdf/us/file_exchange/CategoryIDs-US.csv"
        );
        assert_eq!(
            ebay_category_ids_url("uk"),
            "https://pics.ebay.com/aw/pics/pdf/us/file_exchange/CategoryIDs-UK.csv"
        );
    }

    #[test]
    fn parses_ebay_file_exchange_category_ids_csv() {
        let cats = parse_ebay_category_ids_csv(EBAY_IDS_IT);
        let torino = cats.iter().find(|c| c.id == "45438").expect("Torino 45438");
        assert!(torino.it.contains("Torino"), "{}", torino.it);
        assert!(torino.it.contains("Piemonte"), "{}", torino.it);
        assert!(torino.it.contains("Cartoline"), "{}", torino.it);
        assert!(
            cats.iter().any(|c| c.it.contains("T-shirt, maglie e camicie")),
            "quoted comma in path"
        );
        let long = cats.iter().find(|c| c.id == "184325").expect("long path");
        assert!(
            long.it.len() > 180,
            "File Exchange paths can exceed the old HTML 180-char cap: {}",
            long.it.len()
        );
        let us = parse_ebay_category_ids_csv(EBAY_IDS_US);
        assert!(us.iter().any(|c| c.id == "37908" && c.en.contains("Antiques")));
    }

    #[test]
    fn parses_ebay_category_ids_csv_with_bom() {
        let with_bom = format!("\u{feff}{EBAY_IDS_IT}");
        let cats = parse_ebay_category_ids_csv(&with_bom);
        assert!(cats.iter().any(|c| c.id == "45438"));
    }

    #[test]
    fn load_ebay_tree_uses_file_exchange_category_ids_csv() {
        let body = EBAY_IDS_IT.to_string();
        let cats = load_ebay_tree("IT", "it", |url| {
            assert!(
                url.contains("CategoryIDs-IT.csv"),
                "unexpected fetch {url}"
            );
            Ok(body.clone())
        })
        .unwrap();
        assert!(cats.iter().any(|c| c.id == "45438"));
        assert!(cats.iter().any(|c| c.it.to_lowercase().contains("torino")));
        let labels: Vec<String> = cats.iter().map(|c| c.it.to_lowercase()).collect();
        let mut expected = labels.clone();
        expected.sort();
        assert_eq!(labels, expected);
    }

    #[test]
    fn sorts_ebay_categories_alphabetically() {
        let mut cats = parse_ebay_category_ids_csv(EBAY_IDS_IT);
        sort_ebay_categories(&mut cats, "it");
        let labels: Vec<String> = cats.iter().map(|c| c.it.to_lowercase()).collect();
        let mut expected = labels.clone();
        expected.sort();
        assert_eq!(labels, expected);
    }

    #[cfg(feature = "desktop")]
    #[test]
    #[ignore]
    fn live_category_search_id_resolves_ongoing_csv_ids() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/ongoing.csv");
        let preview = crate::converter::parse_delcampe_file(&path, crate::i18n::Lang::It)
            .expect("parse ongoing.csv");
        let mut ids: Vec<String> = preview
            .listings
            .iter()
            .map(|row| row.category_id.trim().to_string())
            .filter(|id| !id.is_empty())
            .collect();
        ids.sort();
        ids.dedup();
        assert_eq!(
            ids.iter().cloned().collect::<HashSet<_>>(),
            HashSet::from(["9434".into(), "9481".into(), "22058".into()])
        );

        let hints: Vec<DelcampeListingHint> = preview
            .listings
            .iter()
            .map(|row| DelcampeListingHint {
                category_id: row.category_id.clone(),
            })
            .collect();
        let names = resolve_delcampe_listings(&hints, "it", |url| crate::desktop::fetch_url(url))
            .expect("resolve Delcampe names via category-search-id");
        assert!(
            names["9434"].contains("Bari"),
            "9434 → {}",
            names["9434"]
        );
        assert!(
            names["9481"].contains("Perugia"),
            "9481 → {}",
            names["9481"]
        );
        assert!(
            names["22058"].contains("Illustratori"),
            "22058 → {}",
            names["22058"]
        );
    }

    #[cfg(feature = "desktop")]
    #[test]
    #[ignore]
    fn live_ebay_category_ids_csv_includes_torino() {
        let cats = load_ebay_tree("IT", "it", |url| crate::desktop::fetch_url(url))
            .expect("download CategoryIDs-IT.csv");
        assert!(
            cats.len() > 1000,
            "File Exchange IT list too small ({} categories)",
            cats.len()
        );
        let torino = cats.iter().find(|c| c.id == "45438").expect("missing 45438");
        assert!(
            torino.it.to_lowercase().contains("torino"),
            "{}",
            torino.it
        );
    }
}
