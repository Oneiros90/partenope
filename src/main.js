import { applyI18n, setLocale, t } from "./i18n.js";

const SETTINGS_KEY = "partenope-settings";
const isTauri = Boolean(window.__TAURI__?.core);
const invoke = window.__TAURI__?.core?.invoke;

const fields = {
  marketplace: "marketplace",
  exchangeRate: "exchangeRate",
  location: "location",
  defaultCategory: "defaultCategory",
  conditionId: "conditionId",
  shippingType: "shippingType",
  shippingService1: "shippingService1",
  shippingCost1: "shippingCost1",
  shippingService2: "shippingService2",
  shippingCost2: "shippingCost2",
  dispatchTimeMax: "dispatchTimeMax",
  returnsAccepted: "returnsAccepted",
  returnsWithin: "returnsWithin",
  refundOption: "refundOption",
  shippingCostPaidBy: "shippingCostPaidBy",
  manufacturerName: "manufacturerName",
  manufacturerAddressLine1: "manufacturerAddressLine1",
  manufacturerAddressLine2: "manufacturerAddressLine2",
  manufacturerCity: "manufacturerCity",
  manufacturerCountry: "manufacturerCountry",
  manufacturerPostalCode: "manufacturerPostalCode",
  manufacturerState: "manufacturerState",
  manufacturerPhone: "manufacturerPhone",
  manufacturerEmail: "manufacturerEmail",
  manufacturerContactUrl: "manufacturerContactUrl",
};

const currencyByMarket = {
  US: "USD",
  IT: "EUR",
  UK: "GBP",
  DE: "EUR",
  FR: "EUR",
};

let currentPath = null;
let currentText = null;
let sourceCurrencies = [];
let wasmMod;

function $(id) {
  return document.getElementById(id);
}

function localeTag() {
  return navigator.language || "en";
}

async function getWasm() {
  if (!wasmMod) {
    wasmMod = await import("./wasm/partenope_wasm.js");
    await wasmMod.default();
  }
  return wasmMod;
}

function setStatus(text, kind = "") {
  const el = $("status");
  el.textContent = text;
  el.className = `status ${kind}`.trim();
}

function readSettings() {
  const settings = {};
  for (const [key, id] of Object.entries(fields)) {
    const el = $(id);
    settings[key] = key === "exchangeRate" ? Number(el.value || 1) : el.value;
  }
  return settings;
}

function writeSettings(settings) {
  for (const [key, id] of Object.entries(fields)) {
    if (settings[key] === undefined || settings[key] === null) continue;
    $(id).value = settings[key];
  }
  updateRateHint();
}

function updateRateHint() {
  const market = $("marketplace").value;
  const target = currencyByMarket[market] || "USD";
  const src = sourceCurrencies[0];
  const hint = $("rate-hint");
  if (src && src !== target) {
    hint.textContent = t("rateHintConvert", { src, target });
  } else {
    hint.textContent = t("rateHintDefault");
  }
}

function suggestedName() {
  const now = new Date();
  const y = now.getFullYear();
  const m = String(now.getMonth() + 1).padStart(2, "0");
  const d = String(now.getDate()).padStart(2, "0");
  return `partenope-ebay-${y}${m}${d}.csv`;
}

function applyPreview(preview) {
  currentPath = preview.path;
  sourceCurrencies = preview.currencies || [];
  $("preview").classList.remove("hidden");
  $("preview-count").textContent = t("previewReady", { count: preview.count });
  $("preview-path").textContent = preview.path;
  $("preview-titles").innerHTML = preview.titles
    .map((title) => `<li>${escapeHtml(title)}</li>`)
    .join("");
  $("preview-warnings").textContent = (preview.warnings || []).slice(0, 8).join("\n");
  $("btn-export").disabled = false;
  updateRateHint();
  setStatus(t("loaded", { count: preview.count }), "ok");
}

async function showPreview(path) {
  const preview = await invoke("parse_delcampe", { path });
  currentText = null;
  applyPreview(preview);
}

async function showPreviewText(name, text) {
  const wasm = await getWasm();
  const preview = JSON.parse(wasm.parse_csv(text, name, localeTag()));
  currentText = text;
  applyPreview(preview);
}

async function loadFileObject(file) {
  if (isTauri && file.path) {
    await showPreview(file.path);
    return;
  }
  await showPreviewText(file.name, await file.text());
}

function escapeHtml(value) {
  return value
    .replaceAll("&", "&amp;")
    .replaceAll("<", "&lt;")
    .replaceAll(">", "&gt;")
    .replaceAll('"', "&quot;");
}

async function loadFromDialog() {
  try {
    if (isTauri) {
      const path = await invoke("pick_delcampe_csv");
      if (path) await showPreview(path);
      return;
    }
    const input = $("file-input");
    input.value = "";
    input.click();
  } catch (err) {
    setStatus(String(err), "err");
  }
}

function downloadCsv(contents, filename) {
  const blob = new Blob([contents], { type: "text/csv;charset=utf-8" });
  const url = URL.createObjectURL(blob);
  const a = document.createElement("a");
  a.href = url;
  a.download = filename;
  document.body.appendChild(a);
  a.click();
  a.remove();
  URL.revokeObjectURL(url);
}

async function exportCsv() {
  if (!currentPath && !currentText) {
    setStatus(t("loadFirst"), "err");
    return;
  }
  try {
    const settings = readSettings();
    let result;
    if (isTauri && currentText == null) {
      result = await invoke("convert_csv", {
        inputPath: currentPath,
        settings,
        suggestedName: suggestedName(),
      });
      if (!result) {
        setStatus(t("exportCanceled"));
        return;
      }
    } else {
      const wasm = await getWasm();
      result = JSON.parse(wasm.convert_csv(currentText, JSON.stringify(settings), localeTag()));
      downloadCsv(result.csv, suggestedName());
      persistSettings(settings);
    }
    const extra =
      result.warnings && result.warnings.length
        ? t("warningsSuffix", { count: result.warnings.length })
        : "";
    setStatus(
      t("exported", {
        count: result.written,
        path: result.outputPath || suggestedName(),
        extra,
      }),
      "ok",
    );
  } catch (err) {
    setStatus(String(err), "err");
  }
}

async function openEbay() {
  try {
    const marketplace = $("marketplace").value;
    if (isTauri) {
      await invoke("open_ebay_upload", { marketplace });
      return;
    }
    const wasm = await getWasm();
    window.open(wasm.ebayUploadUrl(marketplace), "_blank", "noopener,noreferrer");
  } catch (err) {
    setStatus(String(err), "err");
  }
}

async function setupDrop() {
  const zone = $("dropzone");
  if (isTauri) {
    try {
      const webview =
        window.__TAURI__.webview?.getCurrentWebview?.() ||
        window.__TAURI__.webviewWindow?.getCurrentWebviewWindow?.();
      if (webview?.onDragDropEvent) {
        await webview.onDragDropEvent((event) => {
          const payload = event.payload;
          if (payload.type === "enter" || payload.type === "over") {
            zone.classList.add("over");
          } else if (payload.type === "leave") {
            zone.classList.remove("over");
          } else if (payload.type === "drop") {
            zone.classList.remove("over");
            const path = payload.paths?.[0];
            if (path) showPreview(path).catch((err) => setStatus(String(err), "err"));
          }
        });
        return;
      }
    } catch {
      // fallback HTML5
    }
  }

  zone.addEventListener("dragover", (e) => {
    e.preventDefault();
    zone.classList.add("over");
  });
  zone.addEventListener("dragleave", () => zone.classList.remove("over"));
  zone.addEventListener("drop", async (e) => {
    e.preventDefault();
    zone.classList.remove("over");
    const file = e.dataTransfer?.files?.[0];
    if (!file) {
      setStatus(t("dropFallback"), "err");
      return;
    }
    try {
      await loadFileObject(file);
    } catch (err) {
      setStatus(String(err), "err");
    }
  });
}

function persistSettings(settings) {
  if (isTauri) {
    invoke("save_settings", { settings }).catch(() => {});
    return;
  }
  try {
    localStorage.setItem(SETTINGS_KEY, JSON.stringify(settings));
  } catch {
    // ignore quota / private mode
  }
}

function loadLocalSettings() {
  try {
    const raw = localStorage.getItem(SETTINGS_KEY);
    return raw ? JSON.parse(raw) : null;
  } catch {
    return null;
  }
}

let saveTimer;
function scheduleSave() {
  clearTimeout(saveTimer);
  saveTimer = setTimeout(() => persistSettings(readSettings()), 400);
}

window.addEventListener("DOMContentLoaded", async () => {
  if (isTauri) {
    try {
      setLocale(await invoke("app_locale"));
    } catch {
      setLocale(localeTag());
    }
  } else {
    setLocale(localeTag());
  }
  applyI18n();

  $("btn-load").addEventListener("click", loadFromDialog);
  $("btn-export").addEventListener("click", exportCsv);
  $("btn-ebay").addEventListener("click", openEbay);
  $("file-input").addEventListener("change", async (e) => {
    const file = e.target.files?.[0];
    if (!file) return;
    try {
      await loadFileObject(file);
    } catch (err) {
      setStatus(String(err), "err");
    }
  });
  $("marketplace").addEventListener("change", () => {
    updateRateHint();
    scheduleSave();
  });
  for (const id of Object.values(fields)) {
    $(id).addEventListener("change", scheduleSave);
    $(id).addEventListener("input", scheduleSave);
  }

  try {
    const settings = isTauri ? await invoke("load_settings") : loadLocalSettings();
    writeSettings(
      settings || {
        marketplace: "US",
        exchangeRate: 1,
        defaultCategory: "262042",
        conditionId: "3000",
        shippingType: "Flat",
      },
    );
  } catch {
    writeSettings({
      marketplace: "US",
      exchangeRate: 1,
      defaultCategory: "262042",
      conditionId: "3000",
      shippingType: "Flat",
    });
  }

  await setupDrop();
});
