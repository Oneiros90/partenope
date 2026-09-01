import { applyI18n, currentLocale, setLocale, t } from "./i18n.js";
import { bindCombobox } from "./combobox.js";
import {
  TITLE_MAX,
  delcampeLabel,
  ebayLabel,
  loadEbayCategories,
  resolveDelcampeNames,
  sortEbayCatalog,
} from "./categories.js";

const SETTINGS_KEY = "partenope-settings";
const isTauri = Boolean(window.__TAURI__?.core);
const invoke = window.__TAURI__?.core?.invoke;

const fields = {
  marketplace: "marketplace",
  exchangeRate: "exchangeRate",
  location: "location",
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
let listings = [];
let categoryMap = {};
let delcampeNames = {};
let ebayCatalog = [];
let sortKey = "index";
let sortDir = 1;

function $(id) {
  return document.getElementById(id);
}

function localeTag() {
  return navigator.language || "en";
}

function charCount(value) {
  return [...String(value || "")].length;
}

async function getWasm() {
  if (!wasmMod) {
    wasmMod = await import("./wasm/partenope_wasm.js");
    await wasmMod.default();
  }
  return wasmMod;
}

async function fetchText(url) {
  const headers = {};
  if (url.includes("delcampe.net")) {
    headers["X-Requested-With"] = "XMLHttpRequest";
    headers.Accept = "application/json, text/javascript, */*; q=0.01";
  } else if (url.includes("pics.ebay.com")) {
    headers.Accept = "text/csv, text/plain, */*; q=0.8";
  }
  const response = await fetch(url, { headers });
  if (!response.ok) {
    throw new Error(`HTTP ${response.status}`);
  }
  return response.text();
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
  settings.categoryMap = { ...categoryMap };
  return settings;
}

function writeSettings(settings) {
  for (const [key, id] of Object.entries(fields)) {
    if (settings[key] === undefined || settings[key] === null) continue;
    $(id).value = settings[key];
  }
  if (settings.categoryMap && typeof settings.categoryMap === "object") {
    categoryMap = { ...settings.categoryMap };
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

function resolvedEbayId(listing) {
  if (listing.ebayCategory) return listing.ebayCategory;
  return categoryMap[listing.categoryId] || "";
}

function comboConfig(getValue, setValue, { automatic = false } = {}) {
  return {
    options: ebayCatalog,
    locale: currentLocale(),
    extraOptions: automatic ? [{ id: "", label: t("categoryAutomatic") }] : [],
    placeholder: automatic ? t("categoryAutomatic") : t("comboSearch"),
    searchPlaceholder: t("comboSearch"),
    getValue,
    setValue,
    onChange() {
      renderListings();
      renderCategoryMap();
      scheduleSave();
    },
  };
}

function categoryIo() {
  return { isTauri, invoke, fetchText, getWasm };
}

function visibleListings() {
  const query = ($("listing-search")?.value || "").trim().toLowerCase();
  const truncatedOnly = $("filter-truncated")?.checked;
  const rows = listings.filter((row) => {
    if (truncatedOnly && charCount(row.title) <= TITLE_MAX) return false;
    if (!query) return true;
    const hay = [
      row.title,
      delcampeLabel(delcampeNames, row.categoryId),
      ebayLabel(ebayCatalog, resolvedEbayId(row), currentLocale()) || t("categoryAutomatic"),
    ]
      .join(" ")
      .toLowerCase();
    return hay.includes(query);
  });
  rows.sort((a, b) => {
    let cmp = 0;
    if (sortKey === "title") {
      cmp = a.title.localeCompare(b.title);
    } else if (sortKey === "delcampe") {
      cmp = delcampeLabel(delcampeNames, a.categoryId).localeCompare(
        delcampeLabel(delcampeNames, b.categoryId),
      );
    } else if (sortKey === "ebay") {
      cmp = (ebayLabel(ebayCatalog, resolvedEbayId(a), currentLocale()) || t("categoryAutomatic")).localeCompare(
        ebayLabel(ebayCatalog, resolvedEbayId(b), currentLocale()) || t("categoryAutomatic"),
      );
    } else {
      cmp = a.index - b.index;
    }
    return cmp * sortDir;
  });
  return rows;
}

function renderListings() {
  const body = $("listings-body");
  if (!body) return;
  const scroller = body.closest(".table-scroll");
  const top = scroller?.scrollTop || 0;
  const rows = visibleListings();
  $("listings-empty")?.classList.toggle("hidden", rows.length > 0 || listings.length === 0);
  body.innerHTML = rows
    .map((row) => {
      const over = charCount(row.title) > TITLE_MAX;
      const photo = row.imageUrl
        ? `<a class="thumb-link" href="${escapeHtml(row.imageUrl)}" data-url="${escapeHtml(row.imageUrl)}" target="_blank" rel="noopener noreferrer"><img class="thumb" src="${escapeHtml(row.imageUrl)}" alt="" loading="lazy" /></a>`
        : `<span class="thumb-empty"></span>`;
      return `<tr data-index="${row.index}">
        <td class="col-photo">${photo}</td>
        <td>
          <div class="title-cell">
            <input class="title-input" data-index="${row.index}" value="${escapeHtml(row.title)}" />
            <span class="title-warn ${over ? "" : "hidden"}" title="${escapeHtml(t("titleTooLong", { max: TITLE_MAX }))}">▲</span>
          </div>
        </td>
        <td class="cat-cell" title="${escapeHtml(delcampeLabel(delcampeNames, row.categoryId))}">${escapeHtml(delcampeLabel(delcampeNames, row.categoryId))}</td>
        <td><button type="button" class="ebay-combo" data-index="${row.index}"></button></td>
      </tr>`;
    })
    .join("");

  body.querySelectorAll(".thumb-link").forEach((link) => {
    link.addEventListener("click", async (event) => {
      if (!isTauri) return;
      event.preventDefault();
      try {
        await invoke("open_url", { url: link.dataset.url });
      } catch (err) {
        setStatus(String(err), "err");
      }
    });
  });

  body.querySelectorAll(".title-input").forEach((input) => {
    input.addEventListener("input", () => {
      const listing = listings.find((item) => item.index === Number(input.dataset.index));
      if (!listing) return;
      listing.title = input.value;
      const warn = input.parentElement.querySelector(".title-warn");
      warn?.classList.toggle("hidden", charCount(listing.title) <= TITLE_MAX);
    });
    input.addEventListener("blur", () => {
      if ($("filter-truncated")?.checked) renderListings();
    });
  });

  body.querySelectorAll(".ebay-combo").forEach((btn) => {
    const listing = listings.find((item) => item.index === Number(btn.dataset.index));
    if (!listing) return;
    bindCombobox(
      btn,
      comboConfig(
        () => listing.ebayCategory,
        (id) => {
          listing.ebayCategory = id;
        },
        { automatic: true },
      ),
    );
  });

  document.querySelectorAll("#listings-table .sort").forEach((btn) => {
    btn.dataset.dir = sortKey === btn.dataset.sort ? (sortDir === 1 ? "asc" : "desc") : "";
  });
  if (scroller) scroller.scrollTop = top;
}

function uniqueDelcampeIds() {
  const ids = [];
  for (const row of listings) {
    const id = row.categoryId.trim();
    if (id && !ids.includes(id)) ids.push(id);
  }
  ids.sort((a, b) => delcampeLabel(delcampeNames, a).localeCompare(delcampeLabel(delcampeNames, b)));
  return ids;
}

function renderCategoryMap() {
  const body = $("category-map-body");
  const section = $("category-map");
  if (!body || !section) return;
  const ids = uniqueDelcampeIds();
  section.classList.toggle("hidden", listings.length === 0);
  body.innerHTML = ids
    .map((id) => {
      const name = delcampeLabel(delcampeNames, id);
      return `<tr data-delcampe="${escapeHtml(id)}">
        <td class="cat-cell" title="${escapeHtml(name)}">${escapeHtml(name)}</td>
        <td><button type="button" class="map-combo" data-delcampe="${escapeHtml(id)}"></button></td>
      </tr>`;
    })
    .join("");
  body.querySelectorAll(".map-combo").forEach((btn) => {
    const id = btn.dataset.delcampe;
    bindCombobox(
      btn,
      comboConfig(
        () => categoryMap[id] || "",
        (value) => {
          if (value) categoryMap[id] = value;
          else delete categoryMap[id];
        },
      ),
    );
  });
}

function listingOverrides() {
  return listings.map((row) => ({
    index: row.index,
    title: row.title,
    ebayCategory: row.ebayCategory || "",
  }));
}

function applyPreview(preview) {
  currentPath = preview.path;
  sourceCurrencies = preview.currencies || [];
  listings = (preview.listings || []).map((row) => ({
    index: row.index,
    title: row.title || "",
    categoryId: row.categoryId || "",
    imageUrl: row.imageUrl || "",
    ebayCategory: "",
  }));
  $("preview").classList.remove("hidden");
  $("preview-count").textContent = t("previewReady", { count: preview.count });
  $("preview-path").textContent = preview.path;
  $("preview-warnings").textContent = (preview.warnings || []).slice(0, 8).join("\n");
  $("btn-export").disabled = false;
  $("listing-search").value = "";
  $("filter-truncated").checked = false;
  sortKey = "index";
  sortDir = 1;
  renderListings();
  renderCategoryMap();
  updateRateHint();
}

function setDropLoading(on) {
  $("dropzone")?.classList.toggle("loading", Boolean(on));
  const btn = $("btn-load");
  if (btn) btn.disabled = Boolean(on);
  $("drop-loading")?.classList.toggle("hidden", !on);
}

async function finishPreview(preview) {
  setStatus(t("resolvingCategories"));
  try {
    delcampeNames = await resolveDelcampeNames(
      currentLocale(),
      preview.listings || [],
      categoryIo(),
    );
  } catch (err) {
    delcampeNames = {};
    setStatus(String(err), "err");
  }
  applyPreview(preview);
  const total = uniqueDelcampeIds().length;
  const resolved = uniqueDelcampeIds().filter((id) => delcampeNames[id] && delcampeNames[id] !== id).length;
  if (total && resolved < total) {
    setStatus(t("categoriesPartial", { resolved: String(resolved), total: String(total) }), "err");
  } else {
    setStatus(t("loaded", { count: preview.count }), "ok");
  }
}

async function showPreview(path) {
  setDropLoading(true);
  try {
    const preview = await invoke("parse_delcampe", { path });
    currentText = null;
    await finishPreview(preview);
  } finally {
    setDropLoading(false);
  }
}

async function showPreviewText(name, text) {
  setDropLoading(true);
  try {
    const wasm = await getWasm();
    const preview = JSON.parse(wasm.parse_csv(text, name, localeTag()));
    currentText = text;
    await finishPreview(preview);
  } finally {
    setDropLoading(false);
  }
}

async function loadFileObject(file) {
  if (isTauri && file.path) {
    await showPreview(file.path);
    return;
  }
  await showPreviewText(file.name, await file.text());
}

function escapeHtml(value) {
  return String(value ?? "")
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
    const overrides = listingOverrides();
    let result;
    if (isTauri && currentText == null) {
      result = await invoke("convert_csv", {
        inputPath: currentPath,
        settings,
        suggestedName: suggestedName(),
        overrides,
      });
      if (!result) {
        setStatus(t("exportCanceled"));
        return;
      }
    } else {
      const wasm = await getWasm();
      result = JSON.parse(
        wasm.convert_csv(currentText, JSON.stringify(settings), localeTag(), JSON.stringify(overrides)),
      );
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

function setEbayCatalog(rows) {
  const sorted = sortEbayCatalog(rows, currentLocale());
  ebayCatalog.length = 0;
  ebayCatalog.push(...sorted);
}

async function loadEbayCatalog() {
  setStatus(t("loadingEbay"));
  try {
    setEbayCatalog(
      await loadEbayCategories($("marketplace")?.value || "US", currentLocale(), categoryIo()),
    );
    if (listings.length) {
      renderListings();
      renderCategoryMap();
    }
    if (!ebayCatalog.length) {
      setStatus(t("ebayEmpty"), "err");
    } else {
      setStatus(t("ebayReady", { count: ebayCatalog.length }), "ok");
    }
  } catch (err) {
    setStatus(String(err), "err");
  }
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
    ebayCatalog.length = 0;
    loadEbayCatalog();
  });
  $("listing-search").addEventListener("input", renderListings);
  $("filter-truncated").addEventListener("change", renderListings);
  document.querySelectorAll("#listings-table .sort").forEach((btn) => {
    btn.addEventListener("click", () => {
      const key = btn.dataset.sort;
      if (sortKey === key) sortDir *= -1;
      else {
        sortKey = key;
        sortDir = 1;
      }
      renderListings();
    });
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
        conditionId: "3000",
        shippingType: "Flat",
      },
    );
  } catch {
    writeSettings({
      marketplace: "US",
      exchangeRate: 1,
      conditionId: "3000",
      shippingType: "Flat",
    });
  }

  await setupDrop();
  loadEbayCatalog();
});
