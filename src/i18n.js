const STRINGS = {
  en: {
    tagline: "Convert a Delcampe CSV into eBay upload format",
    dropTitle: "Load Delcampe CSV",
    dropHint: "Drop the file here or choose it from disk",
    chooseFile: "Choose file",
    noFile: "No file",
    settingsTitle: "Selling settings",
    settingsHint: "Required for the upload. Saved automatically.",
    marketplaceLegend: "Marketplace and currency",
    ebaySite: "eBay site",
    exchangeRate: "Exchange rate",
    rateHintDefault: "Used only when the Delcampe currency differs from the eBay currency",
    rateHintConvert: "The CSV is in {src}: 1 {src} = rate × {target}",
    listingLegend: "Listing",
    location: "Location (*Location)",
    condition: "Condition (*ConditionID)",
    conditionUsed: "3000 — Used",
    conditionNew: "1000 — New",
    shippingLegend: "Shipping",
    shippingType: "Type",
    service1: "Domestic service",
    cost1: "Domestic cost",
    service2: "International service",
    cost2: "International cost",
    optDomesticIt: "Italy",
    optDomesticOther: "Other sites",
    optInternational: "International",
    dispatch: "Dispatch days",
    returnsLegend: "Returns",
    returnsPolicy: "Returns policy",
    returnsNotAccepted: "Returns not accepted",
    returnsAccepted: "Returns accepted",
    returnsWithin: "Within",
    days14: "14 days",
    days30: "30 days",
    days60: "60 days",
    refund: "Refund",
    moneyBack: "Money back",
    returnShipping: "Return shipping",
    buyer: "Buyer",
    seller: "Seller",
    gpsr: "GPSR manufacturer (optional)",
    name: "Name",
    address1: "Address 1",
    address2: "Address 2",
    city: "City",
    country: "Country",
    postalCode: "Postal code",
    state: "State / province",
    phone: "Phone",
    email: "Email",
    url: "URL",
    export: "Export eBay CSV",
    openEbay: "Open eBay upload page",
    previewReady: "{count} listings ready",
    loaded: "Loaded: {count} listings",
    loadFirst: "Load a Delcampe CSV first",
    exportCanceled: "Export canceled",
    warningsSuffix: " — {count} warnings",
    exported: "Exported {count} listings to {path}{extra}",
    dropFallback: "Use Choose file to load the CSV",
    exportFromHere: "Export it from here!",
    searchListings: "Search listings…",
    filterTruncated: "Truncated titles",
    colPhoto: "Photo",
    colTitle: "Title",
    colDelcampe: "Delcampe category",
    colEbay: "eBay category",
    categoryAutomatic: "Automatic",
    categoryMapTitle: "Category mapping",
    categoryMapHint:
      "Default eBay category for listings set to Automatic, by Delcampe category.",
    titleTooLong: "Longer than {max} characters: eBay will truncate it",
    comboSearch: "Search categories…",
    resolvingCategories: "Looking up category names…",
    loadingCsv: "Loading CSV and Delcampe categories…",
    loadingEbay: "Loading eBay categories…",
    ebayReady: "Loaded {count} eBay categories",
    ebayEmpty: "Could not load eBay categories from the selected site",
    categoriesPartial: "Resolved {resolved} of {total} Delcampe categories",
    listingsEmpty: "No listings match the current filters",
  },
  it: {
    tagline: "Converti il CSV Delcampe nel formato di upload eBay",
    dropTitle: "Carica il CSV Delcampe",
    dropHint: "Trascina il file qui oppure sceglilo dal disco",
    chooseFile: "Scegli file",
    noFile: "Nessun file",
    settingsTitle: "Impostazioni vendita",
    settingsHint: "Obbligatorie per l’upload. Vengono salvate in automatico.",
    marketplaceLegend: "Marketplace e valuta",
    ebaySite: "Sito eBay",
    exchangeRate: "Tasso di cambio",
    rateHintDefault: "Usato solo se la valuta Delcampe è diversa da quella eBay",
    rateHintConvert: "Il CSV è in {src}: 1 {src} = tasso × {target}",
    listingLegend: "Annuncio",
    location: "Località (*Location)",
    condition: "Condizione (*ConditionID)",
    conditionUsed: "3000 — Usato",
    conditionNew: "1000 — Nuovo",
    shippingLegend: "Spedizione",
    shippingType: "Tipo",
    service1: "Servizio nazionale",
    cost1: "Costo nazionale",
    service2: "Servizio internazionale",
    cost2: "Costo internazionale",
    optDomesticIt: "Italia",
    optDomesticOther: "Altri siti",
    optInternational: "Internazionale",
    dispatch: "Giorni alla spedizione",
    returnsLegend: "Resi",
    returnsPolicy: "Politica resi",
    returnsNotAccepted: "Resi non accettati",
    returnsAccepted: "Resi accettati",
    returnsWithin: "Entro",
    days14: "14 giorni",
    days30: "30 giorni",
    days60: "60 giorni",
    refund: "Rimborso",
    moneyBack: "Rimborso",
    returnShipping: "Spese ritorno",
    buyer: "Acquirente",
    seller: "Venditore",
    gpsr: "Produttore GPSR (opzionale)",
    name: "Nome",
    address1: "Indirizzo 1",
    address2: "Indirizzo 2",
    city: "Città",
    country: "Paese",
    postalCode: "CAP",
    state: "Provincia",
    phone: "Telefono",
    email: "Email",
    url: "URL",
    export: "Esporta CSV eBay",
    openEbay: "Apri pagina upload eBay",
    previewReady: "{count} annunci pronti",
    loaded: "Caricato: {count} annunci",
    loadFirst: "Carica prima un CSV Delcampe",
    exportCanceled: "Esportazione annullata",
    warningsSuffix: " — {count} avvisi",
    exported: "Esportati {count} annunci in {path}{extra}",
    dropFallback: "Usa il pulsante Scegli file per caricare il CSV",
    exportFromHere: "Esportalo da qui!",
    searchListings: "Cerca inserzioni…",
    filterTruncated: "Titoli troncati",
    colPhoto: "Foto",
    colTitle: "Titolo",
    colDelcampe: "Categoria Delcampe",
    colEbay: "Categoria eBay",
    categoryAutomatic: "Automatica",
    categoryMapTitle: "Categorie",
    categoryMapHint:
      "Categoria eBay di default per le inserzioni impostate su Automatica, per ogni categoria Delcampe.",
    titleTooLong: "Oltre {max} caratteri: eBay lo troncherà",
    comboSearch: "Cerca categorie…",
    resolvingCategories: "Ricerca nomi categorie…",
    loadingCsv: "Caricamento CSV e categorie Delcampe…",
    loadingEbay: "Caricamento categorie eBay…",
    ebayReady: "Caricate {count} categorie eBay",
    ebayEmpty: "Impossibile caricare le categorie eBay dal sito scelto",
    categoriesPartial: "Risolte {resolved} di {total} categorie Delcampe",
    listingsEmpty: "Nessuna inserzione corrisponde ai filtri",
  },
};

let current = "en";

export function localeFromTag(tag) {
  return String(tag || "en").toLowerCase().startsWith("it") ? "it" : "en";
}

export function currentLocale() {
  return current;
}

export function setLocale(tag) {
  current = localeFromTag(tag);
  document.documentElement.lang = current;
}

export function t(key, vars = {}) {
  const table = STRINGS[current] || STRINGS.en;
  let value = table[key] || STRINGS.en[key] || key;
  for (const [name, replacement] of Object.entries(vars)) {
    value = value.replaceAll(`{${name}}`, String(replacement));
  }
  return value;
}

export function applyI18n(root = document) {
  root.querySelectorAll("[data-i18n]").forEach((el) => {
    el.textContent = t(el.dataset.i18n);
  });
  root.querySelectorAll("[data-i18n-label]").forEach((el) => {
    el.label = t(el.dataset.i18nLabel);
  });
  root.querySelectorAll("[data-i18n-placeholder]").forEach((el) => {
    el.placeholder = t(el.dataset.i18nPlaceholder);
  });
}
