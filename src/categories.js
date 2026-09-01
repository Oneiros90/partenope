export const TITLE_MAX = 80;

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
  if (io.isTauri) {
    return io.invoke("load_ebay_categories", { marketplace, locale });
  }
  const wasm = await io.getWasm();
  const loader = new wasm.EbayCatalogLoader(marketplace || "US");
  while (true) {
    const url = loader.nextUrl();
    if (!url) break;
    try {
      loader.addPage(url, await io.fetchText(url));
    } catch {
      loader.addPage(url, "");
    }
  }
  return JSON.parse(loader.categoriesJson(locale || "en"));
}
