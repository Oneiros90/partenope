use std::collections::HashMap;
use std::io::{Cursor, Write};
use std::path::Path;
use std::sync::LazyLock;

use regex::Regex;
use serde::{Deserialize, Serialize};

use crate::i18n::Lang;
use crate::settings::{marketplace, Settings};

const TITLE_MAX: usize = 80;

static SPEDITA_NEL: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)spedita\s+nel\s+(\d{4})").unwrap());
static CITY_PROVINCE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)^\s*([A-ZÀ-Ü][A-ZÀ-Ü'\s\.-]+?)\s*\(\s*([A-ZÀ-Ü][A-ZÀ-Ü'\s\.-]+?)\s*\)")
        .unwrap()
});

#[derive(Debug, Clone)]
struct DelcampeRow {
    category_id: String,
    title: String,
    description: String,
    personal_reference: String,
    currency: String,
    selling_type: String,
    price: String,
    initial_quantity: String,
    images: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PreviewListing {
    pub index: usize,
    pub title: String,
    pub category_id: String,
    pub image_url: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Preview {
    pub path: String,
    pub count: usize,
    pub listings: Vec<PreviewListing>,
    pub warnings: Vec<String>,
    pub currencies: Vec<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ListingOverride {
    pub index: usize,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub ebay_category: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConvertResult {
    pub written: usize,
    pub skipped: usize,
    pub output_path: String,
    pub warnings: Vec<String>,
}

struct MappedListing {
    custom_label: String,
    category: String,
    title: String,
    condition_id: String,
    region: String,
    city: String,
    country_of_origin: String,
    country: String,
    theme: String,
    unit_of_sale: String,
    postage_condition: String,
    original: String,
    era: String,
    year_manufactured: String,
    number_in_set: String,
    material: String,
    continent: String,
    signed: String,
    size: String,
    time_period: String,
    pic_url: String,
    description: String,
    format: String,
    duration: String,
    start_price: String,
    quantity: String,
}

pub fn parse_delcampe_file(path: &Path, lang: Lang) -> Result<Preview, String> {
    let bytes = std::fs::read(path)
        .map_err(|e| lang.fmt("csv.read", &[("error", &e.to_string())]))?;
    parse_delcampe_text_named(&decode_csv_bytes(&bytes), &path.display().to_string(), lang)
}

pub fn parse_delcampe_text_named(text: &str, source: &str, lang: Lang) -> Result<Preview, String> {
    let rows = parse_delcampe_text(text, lang)?;
    Ok(preview_from_rows(&rows, source, lang))
}

fn decode_csv_bytes(bytes: &[u8]) -> String {
    if bytes.starts_with(&[0xEF, 0xBB, 0xBF]) {
        String::from_utf8_lossy(&bytes[3..]).into_owned()
    } else {
        String::from_utf8_lossy(bytes).into_owned()
    }
}

fn preview_from_rows(rows: &[DelcampeRow], source: &str, lang: Lang) -> Preview {
    let mut currencies = Vec::new();
    let mut warnings = Vec::new();
    for (i, row) in rows.iter().enumerate() {
        let n = i + 2;
        let row_n = n.to_string();
        if row.title.trim().is_empty() {
            warnings.push(lang.fmt("warn.empty_title", &[("row", &row_n)]));
        }
        if row.images.trim().is_empty() {
            warnings.push(lang.fmt(
                "warn.missing_image",
                &[("row", &row_n), ("title", &row.title)],
            ));
        }
        if row.title.chars().count() > TITLE_MAX {
            warnings.push(lang.fmt(
                "warn.title_will_truncate",
                &[("row", &row_n), ("max", &TITLE_MAX.to_string())],
            ));
        }
        let cur = row.currency.trim().to_uppercase();
        if !cur.is_empty() && !currencies.iter().any(|c| c == &cur) {
            currencies.push(cur);
        }
    }
    let listings = rows
        .iter()
        .enumerate()
        .map(|(index, row)| PreviewListing {
            index,
            title: row.title.trim().to_string(),
            category_id: row.category_id.trim().to_string(),
            image_url: first_image_url(&row.images),
        })
        .collect();
    Preview {
        path: source.to_string(),
        count: rows.len(),
        listings,
        warnings,
        currencies,
    }
}

pub fn convert_file(
    input: &Path,
    output: &Path,
    settings: &Settings,
    overrides: &[ListingOverride],
    lang: Lang,
) -> Result<ConvertResult, String> {
    let bytes = std::fs::read(input)
        .map_err(|e| lang.fmt("csv.read", &[("error", &e.to_string())]))?;
    let (csv_bytes, mut result) =
        convert_text(&decode_csv_bytes(&bytes), settings, overrides, lang)?;
    std::fs::write(output, csv_bytes)
        .map_err(|e| lang.fmt("csv.write", &[("error", &e.to_string())]))?;
    result.output_path = output.display().to_string();
    Ok(result)
}

pub fn convert_text(
    text: &str,
    settings: &Settings,
    overrides: &[ListingOverride],
    lang: Lang,
) -> Result<(Vec<u8>, ConvertResult), String> {
    let missing = settings.missing_required(lang);
    if !missing.is_empty() {
        return Err(lang.fmt("missing.prefix", &[("fields", &missing.join(", "))]));
    }

    let rows = parse_delcampe_text(text, lang)?;
    let mp = marketplace(&settings.marketplace);
    let mut warnings = Vec::new();
    let mut skipped = 0;
    let mut listings = Vec::new();
    let override_by_index: HashMap<usize, &ListingOverride> =
        overrides.iter().map(|item| (item.index, item)).collect();

    for (i, source) in rows.iter().enumerate() {
        let mut row = source.clone();
        let over = override_by_index.get(&i).copied();
        if let Some(title) = over.and_then(|item| item.title.as_deref()) {
            row.title = title.to_string();
        }
        let n = i + 2;
        let row_n = n.to_string();
        if row.title.trim().is_empty() {
            skipped += 1;
            warnings.push(lang.fmt("warn.skipped", &[("row", &row_n)]));
            continue;
        }
        if row.images.trim().is_empty() {
            warnings.push(lang.fmt("warn.no_image", &[("row", &row_n), ("title", &row.title)]));
        }
        let src_cur = row.currency.trim().to_uppercase();
        if !src_cur.is_empty() && src_cur != mp.currency && (settings.exchange_rate - 1.0).abs() < f64::EPSILON {
            warnings.push(lang.fmt(
                "warn.no_rate",
                &[("row", &row_n), ("from", &src_cur), ("to", mp.currency)],
            ));
        }
        listings.push(map_row(&row, settings, over, &mp.currency, n, lang, &mut warnings));
    }

    let csv_bytes = write_ebay_csv_bytes(settings, &listings, lang)?;
    Ok((
        csv_bytes,
        ConvertResult {
            written: listings.len(),
            skipped,
            output_path: String::new(),
            warnings,
        },
    ))
}

fn parse_delcampe_text(text: &str, lang: Lang) -> Result<Vec<DelcampeRow>, String> {
    let text = strip_excel_sep_prefix(text);
    let preferred = detect_delimiter(text);
    let other = if preferred == b';' { b',' } else { b';' };
    let first = parse_with_delimiter(text, preferred, lang);
    if let Ok(rows) = &first {
        if is_plausible_delcampe(rows) {
            return first;
        }
    }
    let second = parse_with_delimiter(text, other, lang);
    if let Ok(rows) = &second {
        if is_plausible_delcampe(rows) {
            return second;
        }
    }
    first.and_then(|rows| {
        if rows.is_empty() {
            Err(lang.t("csv.empty").into())
        } else {
            Ok(rows)
        }
    })
}

fn strip_excel_sep_prefix(text: &str) -> &str {
    let rest = text.trim_start_matches('\u{feff}');
    let first = rest.lines().next().unwrap_or("").trim();
    let lower = first.to_ascii_lowercase();
    if lower.starts_with("sep=") {
        rest.split_once('\n').map(|(_, rest)| rest).unwrap_or("")
    } else {
        rest
    }
}

fn detect_delimiter(text: &str) -> u8 {
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let lower = line.to_ascii_lowercase();
        if lower.starts_with("sep=") {
            return if lower.contains(';') { b';' } else { b',' };
        }
        let semis = line.matches(';').count();
        let commas = line.matches(',').count();
        return if commas > semis { b',' } else { b';' };
    }
    b';'
}

fn parse_with_delimiter(text: &str, delimiter: u8, lang: Lang) -> Result<Vec<DelcampeRow>, String> {
    let mut reader = csv::ReaderBuilder::new()
        .delimiter(delimiter)
        .flexible(true)
        .trim(csv::Trim::Headers)
        .from_reader(Cursor::new(text.as_bytes()));
    let headers = reader
        .headers()
        .map_err(|e| lang.fmt("csv.read", &[("error", &e.to_string())]))?
        .clone();
    if header_index(&headers, "title").is_none() {
        return Err(lang.t("csv.empty").into());
    }
    let mut rows = Vec::new();
    for (i, result) in reader.records().enumerate() {
        let row_n = (i + 2).to_string();
        let record = result.map_err(|e| {
            lang.fmt(
                "csv.invalid",
                &[("row", &row_n), ("error", &e.to_string())],
            )
        })?;
        rows.push(row_from_record(&headers, &record));
    }
    if rows.is_empty() {
        return Err(lang.t("csv.empty").into());
    }
    Ok(rows)
}

fn is_plausible_delcampe(rows: &[DelcampeRow]) -> bool {
    rows.iter().any(|r| !r.title.trim().is_empty())
}

fn header_index(headers: &csv::StringRecord, name: &str) -> Option<usize> {
    headers
        .iter()
        .position(|h| h.trim().eq_ignore_ascii_case(name))
}

fn csv_field(headers: &csv::StringRecord, record: &csv::StringRecord, names: &[&str]) -> String {
    for name in names {
        if let Some(i) = header_index(headers, name) {
            if let Some(value) = record.get(i) {
                return value.to_string();
            }
        }
    }
    String::new()
}

fn row_from_record(headers: &csv::StringRecord, record: &csv::StringRecord) -> DelcampeRow {
    DelcampeRow {
        category_id: csv_field(headers, record, &["category_id"]),
        title: csv_field(headers, record, &["title"]),
        description: csv_field(headers, record, &["description"]),
        personal_reference: csv_field(headers, record, &["personal_reference"]),
        currency: csv_field(headers, record, &["currency"]),
        selling_type: csv_field(headers, record, &["selling_type"]),
        price: csv_field(headers, record, &["price"]),
        initial_quantity: csv_field(headers, record, &["initial_quantity"]),
        images: csv_field(headers, record, &["images", "image"]),
    }
}

fn map_row(
    row: &DelcampeRow,
    settings: &Settings,
    over: Option<&ListingOverride>,
    target_currency: &str,
    line: usize,
    lang: Lang,
    warnings: &mut Vec<String>,
) -> MappedListing {
    let blob = format!("{} {}", row.title, row.description);
    let year = SPEDITA_NEL
        .captures(&blob)
        .and_then(|c| c.get(1))
        .and_then(|m| m.as_str().parse::<u32>().ok());

    let (city, region) = city_and_region(&row.title);
    let title = clip_title(&row.title);
    if row.title.trim().chars().count() > TITLE_MAX {
        warnings.push(lang.fmt(
            "warn.truncated",
            &[("row", &line.to_string()), ("max", &TITLE_MAX.to_string())],
        ));
    }

    let (format, duration) = if row.selling_type.trim().eq_ignore_ascii_case("fixed_price") {
        ("FixedPrice".into(), "GTC".into())
    } else {
        ("Chinese".into(), "7".into())
    };

    let qty = if row.initial_quantity.trim().is_empty() {
        "1".into()
    } else {
        row.initial_quantity.trim().to_string()
    };

    MappedListing {
        custom_label: row.personal_reference.trim().to_string(),
        category: resolve_ebay_category(
            &row.category_id,
            over.and_then(|item| item.ebay_category.as_deref()),
            &settings.category_map,
            line,
            lang,
            warnings,
        ),
        title,
        condition_id: if settings.condition_id.trim().is_empty() {
            "3000".into()
        } else {
            settings.condition_id.trim().to_string()
        },
        region,
        city,
        country_of_origin: "Italy".into(),
        country: "Italy".into(),
        theme: infer_theme(&row.category_id, &blob),
        unit_of_sale: "Single Unit".into(),
        postage_condition: if year.is_some() {
            "Posted".into()
        } else {
            String::new()
        },
        original: "Original".into(),
        era: year.map(era_for_year).unwrap_or("").into(),
        year_manufactured: year.map(|y| y.to_string()).unwrap_or_default(),
        number_in_set: "1".into(),
        material: "Paper".into(),
        continent: "Europe".into(),
        signed: "No".into(),
        size: if blob.to_uppercase().contains("FORMATO GRANDE") {
            "Continental (6 x 4 in)".into()
        } else {
            String::new()
        },
        time_period: year.map(time_period).unwrap_or("").into(),
        pic_url: pic_urls(&row.images),
        description: sanitize_html(&row.description),
        format,
        duration,
        start_price: convert_price(&row.price, &row.currency, target_currency, settings.exchange_rate),
        quantity: qty,
    }
}

fn resolve_ebay_category(
    delcampe_id: &str,
    override_cat: Option<&str>,
    map: &HashMap<String, String>,
    line: usize,
    lang: Lang,
    warnings: &mut Vec<String>,
) -> String {
    if let Some(id) = override_cat.map(str::trim).filter(|value| !value.is_empty()) {
        return id.to_string();
    }
    let key = delcampe_id.trim();
    if let Some(id) = map.get(key).map(|value| value.trim()).filter(|value| !value.is_empty()) {
        return id.to_string();
    }
    warnings.push(lang.fmt(
        "warn.unmapped_category",
        &[("row", &line.to_string()), ("category", key)],
    ));
    "262042".into()
}

fn first_image_url(images: &str) -> String {
    pic_urls(images)
        .split('|')
        .next()
        .filter(|url| !url.is_empty())
        .unwrap_or("")
        .to_string()
}

fn infer_theme(category_id: &str, blob: &str) -> String {
    let upper = blob.to_uppercase();
    if upper.contains("SALUTI") {
        "Greetings".into()
    } else if category_id.trim() == "22058" {
        "Art".into()
    } else {
        "Cities & Towns".into()
    }
}

fn convert_price(price: &str, src_currency: &str, target: &str, rate: f64) -> String {
    let parsed = price.trim().replace(',', ".").parse::<f64>().unwrap_or(0.0);
    let src = src_currency.trim().to_uppercase();
    let dst = target.trim().to_uppercase();
    let value = if !src.is_empty() && src != dst {
        parsed * rate
    } else {
        parsed
    };
    format!("{value:.2}")
}

fn pic_urls(images: &str) -> String {
    let mut urls = Vec::new();
    for part in images.split(['|', ';', '\n', '\r']) {
        let part = part.trim();
        if part.is_empty() {
            continue;
        }
        if part.matches("http").count() > 1 && part.contains(',') {
            for sub in part.split(',') {
                push_pic_url(&mut urls, sub);
            }
        } else {
            push_pic_url(&mut urls, part);
        }
    }
    urls.join("|")
}

fn push_pic_url(urls: &mut Vec<String>, raw: &str) {
    let cleaned = to_https(
        raw.trim()
            .trim_matches(|c| c == '"' || c == '\'')
            .trim_end_matches(';')
            .trim(),
    );
    if cleaned.is_empty() || !cleaned.contains("://") || cleaned.contains(';') {
        return;
    }
    if !urls.iter().any(|u| u == &cleaned) {
        urls.push(cleaned);
    }
}

fn to_https(value: &str) -> String {
    value.replace("http://", "https://")
}

fn sanitize_html(value: &str) -> String {
    to_https(value).replace('"', "'")
}

fn clip_title(title: &str) -> String {
    let trimmed = title.trim();
    let count = trimmed.chars().count();
    if count <= TITLE_MAX {
        return trimmed.to_string();
    }
    let mut out: String = trimmed.chars().take(TITLE_MAX).collect();
    if let Some(idx) = out.rfind(' ') {
        if idx >= 40 {
            out.truncate(idx);
        }
    }
    out
}

fn city_and_region(title: &str) -> (String, String) {
    if let Some(caps) = CITY_PROVINCE.captures(title) {
        let city = title_case(caps.get(1).map(|m| m.as_str()).unwrap_or("").trim());
        let province = caps.get(2).map(|m| m.as_str()).unwrap_or("").trim();
        let region = region_for_province(province).unwrap_or("").to_string();
        return (city, region);
    }
    (String::new(), String::new())
}

fn title_case(s: &str) -> String {
    s.split_whitespace()
        .map(|word| {
            let mut chars = word.chars();
            match chars.next() {
                None => String::new(),
                Some(first) => {
                    first.to_uppercase().collect::<String>() + &chars.as_str().to_lowercase()
                }
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn time_period(year: u32) -> &'static str {
    match year {
        y if y < 1900 => "Pre-1900",
        1900..=1919 => "1900-1919",
        1920..=1929 => "1920-1929",
        1930..=1939 => "1930-1939",
        1940..=1949 => "1940-1949",
        1950..=1959 => "1950-1959",
        1960..=1969 => "1960-1969",
        1970..=1979 => "1970-1979",
        1980..=1989 => "1980-1989",
        1990..=1999 => "1990-1999",
        2000..=2009 => "2000-2009",
        2010..=2019 => "2010-2019",
        _ => "2020-Now",
    }
}

fn era_for_year(year: u32) -> &'static str {
    match year {
        y if y < 1914 => "Europe Era: Pre-1914",
        1914..=1918 => "Europe Era: World War I (1914-1918)",
        1919..=1938 => "Europe Era: Inter-War (1918-1939)",
        1939..=1945 => "Europe Era: World War II (1939-1945)",
        _ => "Europe Era: Post-War (1945-Now)",
    }
}

fn normalize_key(s: &str) -> String {
    s.trim()
        .to_lowercase()
        .replace(['\'', '.', '-'], "")
        .split_whitespace()
        .collect()
}

fn region_for_province(province: &str) -> Option<&'static str> {
    match normalize_key(province).as_str() {
        "aq" | "laquila" | "ch" | "chieti" | "pe" | "pescara" | "te" | "teramo" => Some("Abruzzo"),
        "ao" | "aosta" | "aostavalley" | "valledaosta" => Some("Aosta Valley"),
        "ba" | "bari" | "bt" | "barletta" | "andria" | "trani" | "br" | "brindisi" | "fg"
        | "foggia" | "le" | "lecce" | "ta" | "taranto" => Some("Apulia"),
        "mt" | "matera" | "pz" | "potenza" => Some("Basilicata"),
        "cz" | "catanzaro" | "cs" | "cosenza" | "kr" | "crotone" | "rc" | "reggiocalabria"
        | "vv" | "vibo" | "vibovalentia" => Some("Calabria"),
        "av" | "avellino" | "bn" | "benevento" | "ce" | "caserta" | "na" | "napoli" | "naples"
        | "sa" | "salerno" => Some("Campania"),
        "bo" | "bologna" | "fe" | "ferrara" | "fc" | "forli" | "forlicesena" | "mo" | "modena"
        | "pr" | "parma" | "pc" | "piacenza" | "ra" | "ravenna" | "re" | "reggioemilia" | "rn"
        | "rimini" => Some("Emilia-Romagna"),
        "go" | "gorizia" | "pn" | "pordenone" | "ts" | "trieste" | "ud" | "udine" => {
            Some("Friuli Venezia Giulia")
        }
        "fr" | "frosinone" | "lt" | "latina" | "ri" | "rieti" | "rm" | "roma" | "rome" | "vt"
        | "viterbo" => Some("Lazio"),
        "ge" | "genova" | "genoa" | "im" | "imperia" | "sp" | "laspezia" | "sv" | "savona" => {
            Some("Liguria")
        }
        "bg" | "bergamo" | "bs" | "brescia" | "co" | "como" | "cr" | "cremona" | "lc" | "lecco"
        | "lo" | "lodi" | "mn" | "mantova" | "mi" | "milano" | "milan" | "mb" | "monza"
        | "pv" | "pavia" | "so" | "sondrio" | "va" | "varese" => Some("Lombardy"),
        "an" | "ancona" | "ap" | "ascolipiceno" | "fm" | "fermo" | "mc" | "macerata" | "pu"
        | "pesaro" | "pesarourbino" => Some("Marche"),
        "cb" | "campobasso" | "is" | "isernia" => Some("Molise"),
        "al" | "alessandria" | "at" | "asti" | "bi" | "biella" | "cn" | "cuneo" | "no"
        | "novara" | "to" | "torino" | "turin" | "vb" | "verbania" | "vc" | "vercelli" => {
            Some("Piedmont")
        }
        "ca" | "cagliari" | "nu" | "nuoro" | "or" | "oristano" | "ss" | "sassari" | "su"
        | "sudsardegna" => Some("Sardinia"),
        "ag" | "agrigento" | "cl" | "caltanissetta" | "ct" | "catania" | "en" | "enna" | "me"
        | "messina" | "pa" | "palermo" | "rg" | "ragusa" | "sr" | "siracusa" | "tp" | "trapani" => {
            Some("Sicily")
        }
        "bz" | "bolzano" | "bozen" | "tn" | "trento" => Some("Trentino-South Tyrol"),
        "ar" | "arezzo" | "fi" | "firenze" | "florence" | "gr" | "grosseto" | "li" | "livorno"
        | "lu" | "lucca" | "ms" | "massacarrara" | "pi" | "pisa" | "pt" | "pistoia" | "po"
        | "prato" | "si" | "siena" => Some("Tuscany"),
        "pg" | "perugia" | "tr" | "terni" => Some("Umbria"),
        "bl" | "belluno" | "pd" | "padova" | "padua" | "ro" | "rovigo" | "tv" | "treviso"
        | "ve" | "venezia" | "venice" | "vi" | "vicenza" | "vr" | "verona" => Some("Veneto"),
        _ => None,
    }
}

const DATA_COLUMNS: &[&str] = &[
    "CustomLabel",
    "*Category",
    "StoreCategory",
    "*Title",
    "Subtitle",
    "Relationship",
    "RelationshipDetails",
    "ScheduleTime",
    "*ConditionID",
    "C:Region",
    "C:City",
    "C:Subject",
    "C:Country of Origin",
    "C:Country",
    "C:Theme",
    "C:Unit of Sale",
    "C:Type",
    "C:Postage Condition",
    "C:Original/Licensed Reprint",
    "C:Era",
    "C:Year Manufactured",
    "C:Number of Items in Set",
    "C:Features",
    "C:Material",
    "C:Brand/Publisher",
    "C:Continent",
    "C:Franchise",
    "C:Occasion",
    "C:Character",
    "C:Signed",
    "C:Featured Person",
    "C:Size",
    "C:Artist",
    "C:Time Period Manufactured",
    "C:Signed By",
    "C:California Prop 65 Warning",
    "C:Unit Quantity",
    "C:Unit Type",
    "C:Personalize",
    "C:Personalization Instructions",
    "PicURL",
    "GalleryType",
    "VideoID",
    "*Description",
    "*Format",
    "*Duration",
    "*StartPrice",
    "BuyItNowPrice",
    "BestOfferEnabled",
    "BestOfferAutoAcceptPrice",
    "MinimumBestOfferPrice",
    "*Quantity",
    "ImmediatePayRequired",
    "*Location",
    "ShippingType",
    "ShippingService-1:Option",
    "ShippingService-1:Cost",
    "ShippingService-1:AdditionalCost",
    "ShippingService-1:Priority",
    "ShippingService-2:Option",
    "ShippingService-2:Cost",
    "ShippingService-2:AdditionalCost",
    "ShippingService-2:Priority",
    "IntlShippingService-1:Option",
    "IntlShippingService-1:Cost",
    "IntlShippingService-1:AdditionalCost",
    "IntlShippingService-1:Priority",
    "IntlShippingService-1:Locations",
    "*DispatchTimeMax",
    "PromotionalShippingDiscount",
    "ShippingDiscountProfileID",
    "*ReturnsAcceptedOption",
    "ReturnsWithinOption",
    "RefundOption",
    "ShippingCostPaidByOption",
    "AdditionalDetails",
    "Product Safety Pictograms",
    "Product Safety Statements",
    "Product Safety Component",
    "Regulatory Document Ids",
    "Manufacturer Name",
    "Manufacturer AddressLine1",
    "Manufacturer AddressLine2",
    "Manufacturer City",
    "Manufacturer Country",
    "Manufacturer PostalCode",
    "Manufacturer StateOrProvince",
    "Manufacturer Phone",
    "Manufacturer Email",
    "Manufacturer ContactURL",
    "Responsible Person 1",
    "Responsible Person 1 Type",
    "Responsible Person 1 AddressLine1",
    "Responsible Person 1 AddressLine2",
    "Responsible Person 1 City",
    "Responsible Person 1 Country",
    "Responsible Person 1 PostalCode",
    "Responsible Person 1 StateOrProvince",
    "Responsible Person 1 Phone",
    "Responsible Person 1 Email",
    "Responsible Person 1 ContactURL",
];

fn write_ebay_csv_bytes(
    settings: &Settings,
    listings: &[MappedListing],
    lang: Lang,
) -> Result<Vec<u8>, String> {
    let mp = marketplace(&settings.marketplace);
    let action_header = format!(
        "*Action(SiteID={}|Country={}|Currency={}|Version=1193|CC=UTF-8)",
        mp.site_id, mp.country, mp.currency
    );

    let mut buf = Vec::new();
    buf.extend_from_slice(&[0xEF, 0xBB, 0xBF]);
    write!(
        buf,
        "Info,Version=1.0.0,Template={}\r\n",
        mp.template
    )
    .map_err(|e| lang.fmt("csv.info", &[("error", &e.to_string())]))?;

    let mut wtr = csv::WriterBuilder::new()
        .terminator(csv::Terminator::CRLF)
        .from_writer(buf);

    let mut header = Vec::with_capacity(1 + DATA_COLUMNS.len());
    header.push(action_header);
    header.extend(DATA_COLUMNS.iter().map(|s| (*s).to_string()));
    wtr.write_record(&header)
        .map_err(|e| lang.fmt("csv.headers", &[("error", &e.to_string())]))?;

    for listing in listings {
        wtr.write_record(&listing_record(listing, settings))
            .map_err(|e| lang.fmt("csv.row", &[("error", &e.to_string())]))?;
    }

    wtr.flush()
        .map_err(|e| lang.fmt("csv.flush", &[("error", &e.to_string())]))?;
    wtr.into_inner()
        .map_err(|e| lang.fmt("csv.flush", &[("error", &e.error().to_string())]))
}

fn listing_record(l: &MappedListing, s: &Settings) -> Vec<String> {
    let shipping = resolved_shipping(s);
    let mut row = Vec::with_capacity(1 + DATA_COLUMNS.len());
    row.push("Add".into());
    for col in DATA_COLUMNS {
        row.push(column_value(col, l, s, &shipping));
    }
    row
}

struct ResolvedShipping {
    shipping_type: String,
    domestic1_option: String,
    domestic1_cost: String,
    domestic2_option: String,
    domestic2_cost: String,
    intl_option: String,
    intl_cost: String,
    intl_locations: String,
}

fn is_international_service(code: &str) -> bool {
    code.to_ascii_lowercase().contains("international")
}

fn resolved_shipping(s: &Settings) -> ResolvedShipping {
    let mp = marketplace(&s.marketplace);
    let mut domestic = Vec::new();
    let mut international = Vec::new();

    for (option, cost) in [
        (s.shipping_service_1.trim(), s.shipping_cost_1.trim()),
        (s.shipping_service_2.trim(), s.shipping_cost_2.trim()),
    ] {
        if option.is_empty() {
            continue;
        }
        let cost = if cost.is_empty() { "0.00" } else { cost };
        if is_international_service(option) {
            international.push((option.to_string(), cost.to_string()));
        } else {
            domestic.push((option.to_string(), cost.to_string()));
        }
    }

    if domestic.is_empty() {
        if !international.is_empty() {
            let (_, cost) = international.remove(0);
            domestic.push((mp.default_domestic_service.to_string(), cost));
        } else {
            let fallback = s.shipping_cost_1.trim();
            domestic.push((
                mp.default_domestic_service.to_string(),
                if fallback.is_empty() {
                    "0.00".into()
                } else {
                    fallback.to_string()
                },
            ));
        }
    }

    let (domestic1_option, domestic1_cost) = domestic
        .first()
        .cloned()
        .unwrap_or_else(|| (mp.default_domestic_service.to_string(), "0.00".into()));
    let (domestic2_option, domestic2_cost) = domestic
        .get(1)
        .cloned()
        .unwrap_or_default();
    let (intl_option, intl_cost) = international.first().cloned().unwrap_or_default();
    let intl_locations = if intl_option.is_empty() {
        String::new()
    } else {
        "Worldwide".into()
    };

    ResolvedShipping {
        shipping_type: {
            let t = s.shipping_type.trim();
            if t.is_empty() {
                "Flat".into()
            } else {
                t.to_string()
            }
        },
        domestic1_option,
        domestic1_cost,
        domestic2_option,
        domestic2_cost,
        intl_option,
        intl_cost,
        intl_locations,
    }
}

fn column_value(col: &str, l: &MappedListing, s: &Settings, ship: &ResolvedShipping) -> String {
    match col {
        "CustomLabel" => l.custom_label.clone(),
        "*Category" => l.category.clone(),
        "*Title" => l.title.clone(),
        "*ConditionID" => l.condition_id.clone(),
        "C:Region" => l.region.clone(),
        "C:City" => l.city.clone(),
        "C:Country of Origin" => l.country_of_origin.clone(),
        "C:Country" => l.country.clone(),
        "C:Theme" => l.theme.clone(),
        "C:Unit of Sale" => l.unit_of_sale.clone(),
        "C:Postage Condition" => l.postage_condition.clone(),
        "C:Original/Licensed Reprint" => l.original.clone(),
        "C:Era" => l.era.clone(),
        "C:Year Manufactured" => l.year_manufactured.clone(),
        "C:Number of Items in Set" => l.number_in_set.clone(),
        "C:Material" => l.material.clone(),
        "C:Continent" => l.continent.clone(),
        "C:Signed" => l.signed.clone(),
        "C:Size" => l.size.clone(),
        "C:Time Period Manufactured" => l.time_period.clone(),
        "PicURL" => l.pic_url.clone(),
        "GalleryType" => "Gallery".into(),
        "*Description" => l.description.clone(),
        "*Format" => l.format.clone(),
        "*Duration" => l.duration.clone(),
        "*StartPrice" => l.start_price.clone(),
        "*Quantity" => l.quantity.clone(),
        "*Location" => s.location.trim().to_string(),
        "ShippingType" => ship.shipping_type.clone(),
        "ShippingService-1:Option" => ship.domestic1_option.clone(),
        "ShippingService-1:Cost" => ship.domestic1_cost.clone(),
        "ShippingService-1:AdditionalCost" => {
            if ship.domestic1_option.is_empty() {
                String::new()
            } else {
                "0.00".into()
            }
        }
        "ShippingService-1:Priority" => {
            if ship.domestic1_option.is_empty() {
                String::new()
            } else {
                "1".into()
            }
        }
        "ShippingService-2:Option" => ship.domestic2_option.clone(),
        "ShippingService-2:Cost" => ship.domestic2_cost.clone(),
        "ShippingService-2:AdditionalCost" => {
            if ship.domestic2_option.is_empty() {
                String::new()
            } else {
                "0.00".into()
            }
        }
        "ShippingService-2:Priority" => {
            if ship.domestic2_option.is_empty() {
                String::new()
            } else {
                "2".into()
            }
        }
        "IntlShippingService-1:Option" => ship.intl_option.clone(),
        "IntlShippingService-1:Cost" => ship.intl_cost.clone(),
        "IntlShippingService-1:AdditionalCost" => {
            if ship.intl_option.is_empty() {
                String::new()
            } else {
                "0.00".into()
            }
        }
        "IntlShippingService-1:Priority" => {
            if ship.intl_option.is_empty() {
                String::new()
            } else {
                "1".into()
            }
        }
        "IntlShippingService-1:Locations" => ship.intl_locations.clone(),
        "*DispatchTimeMax" => s.dispatch_time_max.trim().to_string(),
        "*ReturnsAcceptedOption" => s.returns_accepted.trim().to_string(),
        "ReturnsWithinOption" => s.returns_within.trim().to_string(),
        "RefundOption" => s.refund_option.trim().to_string(),
        "ShippingCostPaidByOption" => s.shipping_cost_paid_by.trim().to_string(),
        "Manufacturer Name" => s.manufacturer_name.trim().to_string(),
        "Manufacturer AddressLine1" => s.manufacturer_address_line1.trim().to_string(),
        "Manufacturer AddressLine2" => s.manufacturer_address_line2.trim().to_string(),
        "Manufacturer City" => s.manufacturer_city.trim().to_string(),
        "Manufacturer Country" => s.manufacturer_country.trim().to_string(),
        "Manufacturer PostalCode" => s.manufacturer_postal_code.trim().to_string(),
        "Manufacturer StateOrProvince" => s.manufacturer_state.trim().to_string(),
        "Manufacturer Phone" => s.manufacturer_phone.trim().to_string(),
        "Manufacturer Email" => s.manufacturer_email.trim().to_string(),
        "Manufacturer ContactURL" => s.manufacturer_contact_url.trim().to_string(),
        _ => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::Lang;
    use crate::settings::Settings;
    use std::path::PathBuf;

    fn fixture() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/ongoing.csv")
    }

    fn complete_settings() -> Settings {
        Settings {
            marketplace: "US".into(),
            exchange_rate: 1.10,
            location: "Napoli, Italy".into(),
            category_map: HashMap::from([
                ("9434".into(), "262042".into()),
                ("22058".into(), "262043".into()),
                ("9481".into(), "262043".into()),
            ]),
            condition_id: "3000".into(),
            shipping_type: "Flat".into(),
            shipping_service_1: "StandardInternational".into(),
            shipping_cost_1: "6.50".into(),
            shipping_service_2: String::new(),
            shipping_cost_2: String::new(),
            dispatch_time_max: "3".into(),
            returns_accepted: "ReturnsNotAccepted".into(),
            returns_within: String::new(),
            refund_option: String::new(),
            shipping_cost_paid_by: String::new(),
            manufacturer_name: String::new(),
            manufacturer_address_line1: String::new(),
            manufacturer_address_line2: String::new(),
            manufacturer_city: String::new(),
            manufacturer_country: String::new(),
            manufacturer_postal_code: String::new(),
            manufacturer_state: String::new(),
            manufacturer_phone: String::new(),
            manufacturer_email: String::new(),
            manufacturer_contact_url: String::new(),
        }
    }

    fn read_output(path: &Path) -> String {
        let bytes = std::fs::read(path).unwrap();
        assert_eq!(&bytes[..3], &[0xEF, 0xBB, 0xBF]);
        String::from_utf8(bytes[3..].to_vec()).unwrap()
    }

    #[test]
    fn parses_sample_delcampe_csv() {
        let preview = parse_delcampe_file(&fixture(), Lang::En).unwrap();
        assert_eq!(preview.count, 12);
        assert!(preview.listings[0].title.contains("ALBEROBELLO"));
        assert_eq!(preview.listings[0].category_id, "9434");
        assert!(preview.listings[0].image_url.contains("068_001.jpg"));
        assert_eq!(preview.listings.len(), 12);
        assert_eq!(preview.currencies, vec!["EUR"]);
    }

    #[test]
    fn converts_sample_with_heuristics() {
        let settings = complete_settings();
        let out = std::env::temp_dir().join("partenope-test-ebay.csv");
        let result = convert_file(&fixture(), &out, &settings, &[], Lang::En).unwrap();
        assert_eq!(result.written, 12);
        assert_eq!(result.skipped, 0);

        let text = read_output(&out);
        assert!(text.starts_with("Info,Version=1.0.0,Template=fx_category_template_EBAY_US"));
        assert!(text.contains("*Action(SiteID=US|Country=US|Currency=USD|Version=1193|CC=UTF-8)"));
        assert!(text.contains("https://www.delcampe.net/static/img_large/auction/000/079/399/068_001.jpg"));
        assert!(text.contains("Apulia"));
        assert!(text.contains("Alberobello"));
        assert!(text.contains("Posted"));
        assert!(text.contains("1958"));
        assert!(text.contains("1950-1959"));
        assert!(text.contains("Continental (6 x 4 in)"));
        assert!(text.contains("Greetings"));
        assert!(text.contains("3.08")); // 2.8 * 1.10
        assert!(text.contains("Napoli, Italy"));
        assert!(text.contains("USPSFirstClass"));
        assert!(!text.contains("StandardInternational"));

        let (headers, records) = records_from_output(&text, b',');
        assert_eq!(headers[2], "*Category");
        assert_eq!(records.len(), 12);
        assert_eq!(&records[0][0], "Add");
        assert_eq!(&records[0][2], "262042"); // Alberobello topographical
        assert_eq!(&records[1][2], "262043"); // Morbiducci artist
        let saluti = records
            .iter()
            .find(|r| r.iter().any(|c| c.contains("UMBERTIDE")))
            .unwrap();
        assert_eq!(&saluti[2], "262043");
        assert!(saluti.iter().any(|c| c == "Umbria"));
        assert_eq!(cell(&headers, &records[0], "ShippingService-1:Option"), "USPSFirstClass");
        assert_eq!(cell(&headers, &records[0], "ShippingService-1:Cost"), "6.50");
        assert_eq!(cell(&headers, &records[0], "ShippingService-1:Priority"), "1");
        assert!(cell(&headers, &records[0], "PicURL").contains("068_001.jpg"));
        assert!(!cell(&headers, &records[0], "PicURL").contains(';'));
    }

    fn records_from_output(text: &str, delimiter: u8) -> (Vec<String>, Vec<csv::StringRecord>) {
        let csv_body = text.lines().skip(1).collect::<Vec<_>>().join("\n");
        let mut rdr = csv::ReaderBuilder::new()
            .delimiter(delimiter)
            .flexible(true)
            .from_reader(csv_body.as_bytes());
        let headers = rdr
            .headers()
            .unwrap()
            .iter()
            .map(|s| s.to_string())
            .collect();
        let records = rdr.records().map(|r| r.unwrap()).collect();
        (headers, records)
    }

    fn cell(headers: &[String], row: &csv::StringRecord, name: &str) -> String {
        let i = headers.iter().position(|h| h == name).expect(name);
        row[i].to_string()
    }

    #[test]
    fn italian_marketplace_header() {
        let mut settings = complete_settings();
        settings.marketplace = "IT".into();
        settings.exchange_rate = 1.0;
        settings.shipping_service_1 = "IT_PostePriorityMail".into();
        settings.shipping_cost_1 = "2.00".into();
        settings.shipping_service_2 = "StandardInternational".into();
        settings.shipping_cost_2 = "6.50".into();
        let out = std::env::temp_dir().join("partenope-test-ebay-it.csv");
        convert_file(&fixture(), &out, &settings, &[], Lang::En).unwrap();
        let text = read_output(&out);
        assert!(text.contains("Template=fx_category_template_EBAY_IT"));
        assert!(text.contains("SiteID=IT|Country=IT|Currency=EUR"));
        assert!(text.contains("2.80"));
        let header_line = text.lines().nth(1).expect("action header");
        assert!(
            header_line.contains(",CustomLabel,*Category,"),
            "eBay.it File Exchange expects comma-separated headers, got: {header_line}"
        );
        assert!(!header_line.contains(";CustomLabel;"));

        let (headers, records) = records_from_output(&text, b',');
        assert_eq!(cell(&headers, &records[0], "ShippingService-1:Option"), "IT_PostePriorityMail");
        assert_eq!(cell(&headers, &records[0], "ShippingService-1:Cost"), "2.00");
        assert_eq!(cell(&headers, &records[0], "IntlShippingService-1:Option"), "StandardInternational");
        assert_eq!(cell(&headers, &records[0], "IntlShippingService-1:Cost"), "6.50");
        assert_eq!(cell(&headers, &records[0], "IntlShippingService-1:Locations"), "Worldwide");
        assert!(!cell(&headers, &records[0], "PicURL").contains(';'));
        assert!(!cell(&headers, &records[0], "VideoID").contains(';'));
    }

    #[test]
    fn remaps_international_only_shipping_on_italy() {
        let mut settings = complete_settings();
        settings.marketplace = "IT".into();
        settings.exchange_rate = 1.0;
        let out = std::env::temp_dir().join("partenope-test-ebay-it-remap.csv");
        convert_file(&fixture(), &out, &settings, &[], Lang::En).unwrap();
        let (headers, records) = records_from_output(&read_output(&out), b',');
        assert_eq!(cell(&headers, &records[0], "ShippingService-1:Option"), "IT_PostePriorityMail");
        assert_eq!(cell(&headers, &records[0], "ShippingService-1:Cost"), "6.50");
        assert_eq!(cell(&headers, &records[0], "IntlShippingService-1:Option"), "");
    }

    #[test]
    fn parses_comma_delimited_delcampe_csv() {
        let comma = concat!(
            "category_id,title,description,personal_reference,currency,selling_type,price,initial_quantity,",
            "minimum_bid_step,renew_duration,renew_total_count,shipping_model,weight,sale_end_time,",
            "lister_sale_end_day,option_last_minute_extension,option_anonymous_buyer,option_strong_title,",
            "option_background_color,option_border_color,option_list_promotion,option_homepage_promotion,",
            "has_renewable_options,images\n",
            r#"9481,"UMBERTIDE ( PERUGIA ) SALUTI","CARTOLINA, FORMATO GRANDE",,EUR,fixed_price,2.8,1,,7,99,,,02:38,4,N,N,N,N,N,N,N,0,http://www.delcampe.net/static/img_large/auction/000/079/399/116_001.jpg;http://www.delcampe.net/static/img_large/auction/000/079/399/116_002.jpg"#,
            "\n"
        );
        let rows = parse_delcampe_text(comma, Lang::En).unwrap();
        assert_eq!(rows.len(), 1);
        assert!(rows[0].title.contains("UMBERTIDE"));
        assert_eq!(rows[0].currency, "EUR");
        assert_eq!(
            pic_urls(&rows[0].images),
            "https://www.delcampe.net/static/img_large/auction/000/079/399/116_001.jpg|https://www.delcampe.net/static/img_large/auction/000/079/399/116_002.jpg"
        );
    }

    #[test]
    fn pic_urls_never_contain_semicolons() {
        let joined = pic_urls(
            "http://a.example/1.jpg;http://a.example/2.jpg|https://a.example/3.jpg;",
        );
        assert!(!joined.contains(';'));
        assert_eq!(
            joined,
            "https://a.example/1.jpg|https://a.example/2.jpg|https://a.example/3.jpg"
        );
    }

    #[test]
    fn detects_comma_and_semicolon_delimiters() {
        assert_eq!(detect_delimiter("a;b;c"), b';');
        assert_eq!(detect_delimiter("a,b,c"), b',');
        assert_eq!(detect_delimiter("sep=,\ncategory_id,title"), b',');
    }

    #[test]
    fn refuses_incomplete_settings() {
        let settings = Settings::default();
        let out = std::env::temp_dir().join("partenope-test-empty.csv");
        let err = convert_file(&fixture(), &out, &settings, &[], Lang::En).unwrap_err();
        assert!(err.contains("Location"));
        let err_it = convert_file(&fixture(), &out, &settings, &[], Lang::It).unwrap_err();
        assert!(err_it.contains("Località"));
    }

    #[test]
    fn clips_long_titles() {
        let long = "A".repeat(100);
        let clipped = clip_title(&long);
        assert!(clipped.chars().count() <= TITLE_MAX);
    }

    #[test]
    fn listing_override_title_and_category() {
        let mut settings = complete_settings();
        settings.exchange_rate = 1.0;
        let out = std::env::temp_dir().join("partenope-test-overrides.csv");
        let overrides = [ListingOverride {
            index: 0,
            title: Some("Custom Alberobello title".into()),
            ebay_category: Some("99999".into()),
        }];
        convert_file(&fixture(), &out, &settings, &overrides, Lang::En).unwrap();
        let (headers, records) = records_from_output(&read_output(&out), b',');
        assert_eq!(cell(&headers, &records[0], "*Title"), "Custom Alberobello title");
        assert_eq!(cell(&headers, &records[0], "*Category"), "99999");
        assert_eq!(cell(&headers, &records[1], "*Category"), "262043");
    }

    #[test]
    fn maps_bari_to_apulia() {
        let (city, region) = city_and_region("ALBEROBELLO ( BARI ) LARGO FIERA");
        assert_eq!(city, "Alberobello");
        assert_eq!(region, "Apulia");
    }
}
