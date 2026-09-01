use std::path::PathBuf;

use crate::converter::{ConvertResult, ListingOverride, Preview};
use crate::i18n::Lang;
use crate::settings::Settings;
use tauri::{AppHandle, Manager};
use tauri_plugin_dialog::{DialogExt, FilePath};
use tauri_plugin_opener::OpenerExt;

fn settings_path(app: &AppHandle) -> Result<PathBuf, String> {
    let lang = Lang::system();
    let dir = app
        .path()
        .app_config_dir()
        .map_err(|e| lang.fmt("settings.dir", &[("error", &e.to_string())]))?;
    std::fs::create_dir_all(&dir)
        .map_err(|e| lang.fmt("settings.mkdir", &[("error", &e.to_string())]))?;
    Ok(dir.join("settings.json"))
}

#[tauri::command]
fn app_locale() -> String {
    Lang::system().code().into()
}

#[tauri::command]
fn load_settings(app: AppHandle) -> Result<Settings, String> {
    let lang = Lang::system();
    let path = settings_path(&app)?;
    if !path.exists() {
        return Ok(Settings::default());
    }
    let raw = std::fs::read_to_string(&path)
        .map_err(|e| lang.fmt("settings.read", &[("error", &e.to_string())]))?;
    serde_json::from_str(&raw).or_else(|_| Ok(Settings::default()))
}

#[tauri::command]
fn save_settings(app: AppHandle, settings: Settings) -> Result<(), String> {
    let lang = Lang::system();
    let path = settings_path(&app)?;
    let raw = serde_json::to_string_pretty(&settings)
        .map_err(|e| lang.fmt("settings.serialize", &[("error", &e.to_string())]))?;
    std::fs::write(&path, raw)
        .map_err(|e| lang.fmt("settings.write", &[("error", &e.to_string())]))
}

fn file_path_to_string(file: FilePath) -> Result<String, String> {
    file.into_path()
        .map(|p| p.to_string_lossy().into_owned())
        .map_err(|e| Lang::system().fmt("path.invalid", &[("error", &e.to_string())]))
}

#[tauri::command]
async fn pick_delcampe_csv(app: AppHandle) -> Result<Option<String>, String> {
    let title = Lang::system().t("dialog.open").to_string();
    let (tx, rx) = tokio::sync::oneshot::channel();
    app.dialog()
        .file()
        .add_filter("CSV", &["csv"])
        .set_title(&title)
        .pick_file(move |file| {
            let _ = tx.send(file);
        });
    match rx.await {
        Ok(Some(file)) => Ok(Some(file_path_to_string(file)?)),
        _ => Ok(None),
    }
}

#[tauri::command]
fn parse_delcampe(path: String) -> Result<Preview, String> {
    crate::converter::parse_delcampe_file(&PathBuf::from(path), Lang::system())
}

#[tauri::command]
async fn convert_csv(
    app: AppHandle,
    input_path: String,
    settings: Settings,
    suggested_name: String,
    overrides: Option<Vec<ListingOverride>>,
) -> Result<Option<ConvertResult>, String> {
    let lang = Lang::system();
    save_settings(app.clone(), settings.clone())?;
    let name = if suggested_name.trim().is_empty() {
        "partenope-ebay.csv".into()
    } else {
        suggested_name
    };
    let title = lang.t("dialog.save").to_string();
    let (tx, rx) = tokio::sync::oneshot::channel();
    app.dialog()
        .file()
        .add_filter("CSV", &["csv"])
        .set_file_name(&name)
        .set_title(&title)
        .save_file(move |file| {
            let _ = tx.send(file);
        });
    let Some(file) = rx.await.ok().flatten() else {
        return Ok(None);
    };
    let mut output = PathBuf::from(file_path_to_string(file)?);
    if output.extension().is_none() {
        output.set_extension("csv");
    }
    let result = crate::converter::convert_file(
        &PathBuf::from(input_path),
        &output,
        &settings,
        overrides.as_deref().unwrap_or(&[]),
        lang,
    )?;
    Ok(Some(result))
}

#[tauri::command]
fn open_url(app: AppHandle, url: String) -> Result<(), String> {
    app.opener()
        .open_url(&url, None::<&str>)
        .map_err(|e| Lang::system().fmt("ebay.open", &[("error", &e.to_string())]))
}

#[tauri::command]
fn open_ebay_upload(app: AppHandle, marketplace: Option<String>) -> Result<(), String> {
    let url = crate::settings::ebay_upload_url(marketplace.as_deref().unwrap_or("US"));
    open_url(app, url.to_string())
}

fn http_client() -> &'static reqwest::blocking::Client {
    static CLIENT: std::sync::OnceLock<reqwest::blocking::Client> = std::sync::OnceLock::new();
    CLIENT.get_or_init(|| {
        reqwest::blocking::Client::builder()
            .user_agent("Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/128.0.0.0 Safari/537.36")
            .timeout(std::time::Duration::from_secs(12))
            .redirect(reqwest::redirect::Policy::limited(8))
            .cookie_store(true)
            .build()
            .expect("http client")
    })
}

pub(crate) fn fetch_url(url: &str) -> Result<String, String> {
    let lang = Lang::system();
    if !(url.starts_with("https://") || url.starts_with("http://")) {
        return Err(lang.fmt("http.fetch", &[("error", "unsupported URL")]));
    }
    let client = http_client();
    let mut last_error = String::new();
    for attempt in 0..5 {
        let mut request = client
            .get(url)
            .header("Accept-Language", "it-IT,it;q=0.9,en-US;q=0.8,en;q=0.7");
        if url.contains("delcampe.net") {
            request = request
                .header("X-Requested-With", "XMLHttpRequest")
                .header(
                    "Accept",
                    "application/json, text/javascript, text/html;q=0.9, */*;q=0.8",
                )
                .header(
                    "Referer",
                    if url.contains("/it/") {
                        "https://www.delcampe.net/it/collezionismo/category-id"
                    } else {
                        "https://www.delcampe.net/en_GB/collectables/category-id"
                    },
                );
        } else if url.contains("pics.ebay.com") {
            request = request.header("Accept", "text/csv, text/plain, */*;q=0.8");
        } else {
            request = request.header(
                "Accept",
                "text/html,application/xhtml+xml;q=0.9,*/*;q=0.8",
            );
        }
        let response = request.send()
            .map_err(|e| lang.fmt("http.fetch", &[("error", &e.to_string())]))?;
        let status = response.status();
        if status.as_u16() == 429 {
            last_error = lang.fmt("http.fetch", &[("error", "HTTP 429")]);
            std::thread::sleep(std::time::Duration::from_millis(1200 * (attempt + 1) as u64));
            continue;
        }
        if !status.is_success() {
            return Err(lang.fmt(
                "http.fetch",
                &[("error", &format!("HTTP {status}"))],
            ));
        }
        return response
            .text()
            .map_err(|e| lang.fmt("http.fetch", &[("error", &e.to_string())]));
    }
    Err(last_error)
}

#[tauri::command]
async fn resolve_delcampe_names(
    listings: Vec<crate::categories::DelcampeListingHint>,
    locale: Option<String>,
) -> Result<std::collections::HashMap<String, String>, String> {
    let lang = locale.unwrap_or_else(|| Lang::system().code().to_string());
    tauri::async_runtime::spawn_blocking(move || {
        crate::categories::resolve_delcampe_listings(&listings, &lang, |url| fetch_url(url))
    })
    .await
    .map_err(|e| Lang::system().fmt("http.fetch", &[("error", &e.to_string())]))?
}

#[tauri::command]
async fn load_ebay_categories(
    marketplace: Option<String>,
    locale: Option<String>,
) -> Result<Vec<crate::categories::EbayCategory>, String> {
    let market = marketplace.unwrap_or_else(|| "US".into());
    let lang = locale.unwrap_or_else(|| Lang::system().code().to_string());
    tauri::async_runtime::spawn_blocking(move || {
        crate::categories::load_ebay_tree(&market, &lang, |url| fetch_url(url))
    })
    .await
    .map_err(|e| Lang::system().fmt("http.fetch", &[("error", &e.to_string())]))?
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            app_locale,
            load_settings,
            save_settings,
            pick_delcampe_csv,
            parse_delcampe,
            convert_csv,
            open_ebay_upload,
            open_url,
            resolve_delcampe_names,
            load_ebay_categories
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
