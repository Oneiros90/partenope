export const TITLE_MAX = 80;

/** Cloudflare Worker: CORS-safe catalog proxy (web and Tauri webview). */
export const CATALOG_PROXY = "https://partenope.kfy87mhgh8.workers.dev";

export function ebayCategoryIdsUrl(marketplace) {
  const code = { IT: "IT", UK: "UK", DE: "DE", FR: "FR" }[(marketplace || "US").toUpperCase()] || "US";
  return `https://pics.ebay.com/aw/pics/pdf/us/file_exchange/CategoryIDs-${code}.csv`;
}

export function catalogFetchUrl(url) {
  try {
    const parsed = new URL(url);
    const ebay = parsed.pathname.match(/CategoryIDs-([A-Z]{2})\.csv$/);
    if (
      (parsed.hostname === "pics.ebay.com" || parsed.hostname.endsWith(".ebay.com")) &&
      ebay
    ) {
      return `${CATALOG_PROXY}/ebay/CategoryIDs-${ebay[1]}.csv`;
    }
    const delcampe = parsed.pathname.match(/^\/(it|en_GB)\/category-search-id$/);
    const id = parsed.searchParams.get("id");
    if (
      (parsed.hostname === "www.delcampe.net" || parsed.hostname === "delcampe.net") &&
      delcampe &&
      id
    ) {
      return `${CATALOG_PROXY}/delcampe/${delcampe[1]}/category-search-id?id=${encodeURIComponent(id)}`;
    }
  } catch {
    /* keep original */
  }
  return url;
}

function splitCsvLine(line) {
  const out = [];
  let cur = "";
  let inQuotes = false;
  for (let i = 0; i < line.length; i += 1) {
    const c = line[i];
    if (inQuotes) {
      if (c === '"') {
        if (line[i + 1] === '"') {
          cur += '"';
          i += 1;
        } else {
          inQuotes = false;
        }
      } else {
        cur += c;
      }
    } else if (c === '"') {
      inQuotes = true;
    } else if (c === ",") {
      out.push(cur.trim());
      cur = "";
    } else {
      cur += c;
    }
  }
  out.push(cur.trim());
  return out;
}

/** File Exchange `CategoryIDs-*.csv` (`CategoryID,Category Path`). */
export function parseEbayCategoryIdsCsv(text) {
  const raw = String(text || "").replace(/^\uFEFF/, "");
  const rows = [];
  const seen = new Set();
  for (const line of raw.split(/\r?\n/)) {
    if (!line.trim()) continue;
    const cols = splitCsvLine(line);
    const id = cols[0] || "";
    const path = cols[1] || "";
    if (!id || !/^\d+$/.test(id) || !path) continue;
    if (seen.has(id)) continue;
    seen.add(id);
    rows.push({ id, en: path, it: path });
  }
  return rows;
}

export function delcampeLabel(map, id) {
  const key = String(id || "").trim();
  if (!key) return "";
  return map[key] || key;
}

export function ebayLabel(catalog, id, locale) {
  const key = String(id || "").trim();
  if (!key) return "";
  const row = catalog.find((item) => item.id === key);
  if (!row) return key;
  const it = locale === "it";
  return it ? row.it || row.en || key : row.en || row.it || key;
}

export function sortEbayCatalog(rows, locale) {
  const it = locale === "it";
  return [...(rows || [])].sort((a, b) => {
    const la = (it ? a.it || a.en : a.en || a.it) || a.id || "";
    const lb = (it ? b.it || b.en : b.en || b.it) || b.id || "";
    return la.localeCompare(lb, it ? "it" : "en", { sensitivity: "base" });
  });
}

export async function resolveDelcampeNames(locale, listings, io) {
  const rows = listings || [];
  if (!rows.some((row) => String(row.categoryId || "").trim())) return {};
  if (io.isTauri) {
    return io.invoke("resolve_delcampe_names", { listings: rows, locale });
  }
  const wasm = await io.getWasm();
  const resolver = new wasm.DelcampeResolver(JSON.stringify(rows), locale);
  while (true) {
    const url = resolver.nextUrl();
    if (!url) break;
    try {
      resolver.addPage(url, await io.fetchText(url));
    } catch {
      resolver.addPage(url, "");
    }
  }
  return JSON.parse(resolver.namesJson());
}

export async function loadEbayCategories(marketplace, locale, io) {
  const text = await io.fetchText(ebayCategoryIdsUrl(marketplace));
  return sortEbayCatalog(parseEbayCategoryIdsCsv(text), locale);
}
