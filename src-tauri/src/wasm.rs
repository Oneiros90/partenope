use serde::Serialize;
use wasm_bindgen::prelude::*;

use crate::categories::{self, DelcampeCrawl, EbayLoader};
use crate::converter::{self, ListingOverride};
use crate::i18n::Lang;
use crate::settings::{ebay_upload_url, Settings};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct WasmConvertResult {
    written: usize,
    skipped: usize,
    warnings: Vec<String>,
    csv: String,
}

#[wasm_bindgen]
pub fn parse_csv(text: &str, file_name: &str, locale: &str) -> Result<String, String> {
    let preview = converter::parse_delcampe_text_named(text, file_name, Lang::from_tag(locale))?;
    serde_json::to_string(&preview).map_err(|e| e.to_string())
}

#[wasm_bindgen]
pub fn convert_csv(
    text: &str,
    settings_json: &str,
    locale: &str,
    overrides_json: &str,
) -> Result<String, String> {
    let settings: Settings = serde_json::from_str(settings_json).map_err(|e| e.to_string())?;
    let overrides: Vec<ListingOverride> = if overrides_json.trim().is_empty() {
        Vec::new()
    } else {
        serde_json::from_str(overrides_json).map_err(|e| e.to_string())?
    };
    let (bytes, result) = converter::convert_text(
        text,
        &settings,
        &overrides,
        Lang::from_tag(locale),
    )?;
    let payload = WasmConvertResult {
        written: result.written,
        skipped: result.skipped,
        warnings: result.warnings,
        csv: String::from_utf8_lossy(&bytes).into_owned(),
    };
    serde_json::to_string(&payload).map_err(|e| e.to_string())
}

#[wasm_bindgen(js_name = ebayUploadUrl)]
pub fn wasm_ebay_upload_url(marketplace: &str) -> String {
    ebay_upload_url(marketplace).to_string()
}

#[wasm_bindgen]
pub struct DelcampeResolver {
    crawl: DelcampeCrawl,
}

#[wasm_bindgen]
impl DelcampeResolver {
    #[wasm_bindgen(constructor)]
    pub fn new(listings_json: &str, locale: &str) -> Result<DelcampeResolver, JsValue> {
        let hints: Vec<categories::DelcampeListingHint> =
            serde_json::from_str(listings_json).map_err(|e| JsValue::from_str(&e.to_string()))?;
        Ok(Self {
            crawl: DelcampeCrawl::from_listings(hints, locale),
        })
    }

    #[wasm_bindgen(js_name = nextUrl)]
    pub fn next_url(&mut self) -> Option<String> {
        self.crawl.next_url()
    }

    #[wasm_bindgen(js_name = addPage)]
    pub fn add_page(&mut self, url: &str, html: &str) {
        self.crawl.add_page(url, html);
    }

    #[wasm_bindgen(js_name = namesJson)]
    pub fn names_json(&self) -> String {
        serde_json::to_string(self.crawl.names()).unwrap_or_else(|_| "{}".into())
    }
}

#[wasm_bindgen]
pub struct EbayCatalogLoader {
    loader: EbayLoader,
}

#[wasm_bindgen]
impl EbayCatalogLoader {
    #[wasm_bindgen(constructor)]
    pub fn new(marketplace: &str) -> EbayCatalogLoader {
        Self {
            loader: EbayLoader::new(marketplace),
        }
    }

    #[wasm_bindgen(js_name = nextUrl)]
    pub fn next_url(&mut self) -> Option<String> {
        self.loader.next_url()
    }

    #[wasm_bindgen(js_name = addPage)]
    pub fn add_page(&mut self, url: &str, html: &str) {
        self.loader.add_page(url, html);
    }

    #[wasm_bindgen(js_name = categoriesJson)]
    pub fn categories_json(&self, locale: &str) -> String {
        let mut cats = self.loader.categories().to_vec();
        categories::sort_ebay_categories(&mut cats, locale);
        serde_json::to_string(&cats).unwrap_or_else(|_| "[]".into())
    }
}
