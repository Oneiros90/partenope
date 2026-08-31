import { applyI18n, setLocale, t } from "./i18n.js";

const { invoke } = window.__TAURI__.core;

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
let sourceCurrencies = [];

function $(id) {
  return document.getElementById(id);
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

async function showPreview(path) {
  const preview = await invoke("parse_delcampe", { path });
  currentPath = preview.path;
  sourceCurrencies = preview.currencies || [];
  $("preview").classList.remove("hidden");
  $("preview-count").textContent = t("previewReady", { count: preview.count });
  $("preview-path").textContent = preview.path;
  $("preview-titles").innerHTML = preview.titles
    .map((t) => `<li>${escapeHtml(t)}</li>`)
    .join("");
  $("preview-warnings").textContent = (preview.warnings || []).slice(0, 8).join("\n");
  $("btn-export").disabled = false;
  updateRateHint();
  setStatus(t("loaded", { count: preview.count }), "ok");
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
    const path = await invoke("pick_delcampe_csv");
    if (path) await showPreview(path);
  } catch (err) {
    setStatus(String(err), "err");
  }
}

async function exportCsv() {
  if (!currentPath) {
    setStatus(t("loadFirst"), "err");
    return;
  }
  try {
    const result = await invoke("convert_csv", {
      inputPath: currentPath,
      settings: readSettings(),
      suggestedName: suggestedName(),
    });
    if (!result) {
      setStatus(t("exportCanceled"));
      return;
    }
    const extra =
      result.warnings && result.warnings.length
        ? t("warningsSuffix", { count: result.warnings.length })
        : "";
    setStatus(
      t("exported", {
        count: result.written,
        path: result.outputPath,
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
    await invoke("open_ebay_upload", { marketplace: $("marketplace").value });
  } catch (err) {
    setStatus(String(err), "err");
  }
}

async function setupDrop() {
  const zone = $("dropzone");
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

  zone.addEventListener("dragover", (e) => {
    e.preventDefault();
    zone.classList.add("over");
  });
  zone.addEventListener("dragleave", () => zone.classList.remove("over"));
  zone.addEventListener("drop", async (e) => {
    e.preventDefault();
    zone.classList.remove("over");
    const file = e.dataTransfer?.files?.[0];
    if (file?.path) {
      try {
        await showPreview(file.path);
      } catch (err) {
        setStatus(String(err), "err");
      }
    } else {
      setStatus(t("dropFallback"), "err");
    }
  });
}

let saveTimer;
function scheduleSave() {
  clearTimeout(saveTimer);
  saveTimer = setTimeout(() => {
    invoke("save_settings", { settings: readSettings() }).catch(() => {});
  }, 400);
}

window.addEventListener("DOMContentLoaded", async () => {
  try {
    setLocale(await invoke("app_locale"));
  } catch {
    setLocale(navigator.language || "en");
  }
  applyI18n();

  $("btn-load").addEventListener("click", loadFromDialog);
  $("btn-export").addEventListener("click", exportCsv);
  $("btn-ebay").addEventListener("click", openEbay);
  $("marketplace").addEventListener("change", () => {
    updateRateHint();
    scheduleSave();
  });
  for (const id of Object.values(fields)) {
    $(id).addEventListener("change", scheduleSave);
    $(id).addEventListener("input", scheduleSave);
  }

  try {
    writeSettings(await invoke("load_settings"));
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
