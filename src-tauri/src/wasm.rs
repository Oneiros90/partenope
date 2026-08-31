use serde::Serialize;
use wasm_bindgen::prelude::*;

use crate::converter;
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
pub fn convert_csv(text: &str, settings_json: &str, locale: &str) -> Result<String, String> {
    let settings: Settings = serde_json::from_str(settings_json).map_err(|e| e.to_string())?;
    let (bytes, result) = converter::convert_text(text, &settings, Lang::from_tag(locale))?;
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
