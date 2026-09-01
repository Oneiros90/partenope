const MAX_VISIBLE = 600;

let popup;
let searchInput;
let listEl;
let active = null;
let ignoreScrollUntil = 0;

function ensurePopup() {
  if (popup) return;
  popup = document.createElement("div");
  popup.className = "combo-popup hidden";
  popup.innerHTML =
    '<input type="search" class="combo-search" autocomplete="off" /><ul class="combo-list" role="listbox"></ul>';
  searchInput = popup.querySelector(".combo-search");
  listEl = popup.querySelector(".combo-list");
  document.body.appendChild(popup);

  searchInput.addEventListener("input", () => {
    if (!active) return;
    renderList(active);
  });
  searchInput.addEventListener("keydown", onSearchKey);
  document.addEventListener("mousedown", (event) => {
    if (!popup.classList.contains("hidden") && !popup.contains(event.target) && event.target !== active?.el) {
      closeCombo();
    }
  });
  window.addEventListener("resize", closeCombo);
  window.addEventListener(
    "scroll",
    (event) => {
      if (!popup || popup.classList.contains("hidden")) return;
      if (Date.now() < ignoreScrollUntil) return;
      if (popup.contains(event.target)) return;
      closeCombo();
    },
    true,
  );
}

function onSearchKey(event) {
  if (!active) return;
  const items = [...listEl.querySelectorAll("[data-id]")];
  const current = listEl.querySelector("[aria-selected='true']");
  let idx = items.indexOf(current);
  if (event.key === "ArrowDown") {
    event.preventDefault();
    idx = Math.min(items.length - 1, idx + 1);
    selectIndex(items, idx);
  } else if (event.key === "ArrowUp") {
    event.preventDefault();
    idx = Math.max(0, idx - 1);
    selectIndex(items, idx);
  } else if (event.key === "Enter") {
    event.preventDefault();
    const chosen = items[idx] || items[0];
    if (chosen) pick(chosen.dataset.id, chosen.dataset.label);
  } else if (event.key === "Escape") {
    closeCombo();
  }
}

function selectIndex(items, idx) {
  items.forEach((el, i) => el.setAttribute("aria-selected", i === idx ? "true" : "false"));
  items[idx]?.scrollIntoView({ block: "nearest" });
}

function optionLabel(option, locale) {
  if (option.label) return option.label;
  return locale === "it" ? option.it || option.en || option.id : option.en || option.it || option.id;
}

function asOption(item, locale) {
  return {
    id: item.id,
    label: item.label || optionLabel(item, locale),
  };
}

function filterOptions(config, query) {
  const q = query.trim().toLowerCase();
  const extra = (config.extraOptions || []).map((item) => ({
    id: item.id,
    label: item.label,
  }));
  const catalog = (config.options || []).slice().sort((a, b) =>
    optionLabel(a, config.locale).localeCompare(optionLabel(b, config.locale), config.locale || "en", {
      sensitivity: "base",
    }),
  );
  if (!q) {
    return extra.concat(catalog.slice(0, MAX_VISIBLE).map((item) => asOption(item, config.locale)));
  }
  const matched = [];
  for (const item of extra) {
    if (item.label.toLowerCase().includes(q) || String(item.id).includes(q)) {
      matched.push(item);
    }
  }
  for (const item of catalog) {
    const label = optionLabel(item, config.locale);
    if (label.toLowerCase().includes(q) || item.id.toLowerCase().includes(q)) {
      matched.push({ id: item.id, label });
      if (matched.length >= MAX_VISIBLE) break;
    }
  }
  if (/^\d+$/.test(q) && !matched.some((item) => item.id === q)) {
    matched.unshift({ id: q, label: q });
  }
  return matched;
}

function renderList(config) {
  const rows = filterOptions(config, searchInput.value);
  listEl.innerHTML = rows
    .map((row, i) => {
      const selected = row.id === (config.getValue() || "") ? "true" : i === 0 ? "true" : "false";
      return `<li role="option" data-id="${escapeAttr(row.id)}" data-label="${escapeAttr(row.label)}" aria-selected="${selected}">${escapeHtml(row.label)}</li>`;
    })
    .join("");
  listEl.querySelectorAll("[data-id]").forEach((li) => {
    li.addEventListener("mousedown", (event) => {
      event.preventDefault();
      pick(li.dataset.id, li.dataset.label);
    });
  });
}

function pick(id, label) {
  if (!active) return;
  active.setValue(id);
  active.render();
  active.onChange?.(id, label);
  closeCombo();
}

function placePopup(anchor) {
  const rect = anchor.getBoundingClientRect();
  const width = Math.max(rect.width, 280);
  popup.style.width = `${width}px`;
  popup.style.left = `${Math.min(rect.left, window.innerWidth - width - 8)}px`;
  const below = rect.bottom + 4;
  popup.classList.remove("hidden");
  const height = popup.offsetHeight;
  if (below + height > window.innerHeight - 8 && rect.top > height + 8) {
    popup.style.top = `${rect.top - height - 4}px`;
  } else {
    popup.style.top = `${below}px`;
  }
}

function closeCombo() {
  if (!popup) return;
  popup.classList.add("hidden");
  active = null;
}

function displayLabel(config) {
  const value = config.getValue() || "";
  for (const extra of config.extraOptions || []) {
    if (extra.id === value) return extra.label;
  }
  if (!value) return config.placeholder || "";
  const found = (config.options || []).find((item) => item.id === value);
  if (found) return optionLabel(found, config.locale);
  return value;
}

export function bindCombobox(el, config) {
  ensurePopup();
  el.classList.add("combo");
  el.type = el.tagName === "BUTTON" ? "button" : el.type;
  if (!el.hasAttribute("tabindex")) el.tabIndex = 0;

  const api = {
    el,
    ...config,
    render() {
      el.textContent = displayLabel(this);
      el.title = el.textContent;
      el.classList.toggle("combo-empty", !(this.getValue() || (this.extraOptions || []).some((item) => item.id === (this.getValue() || ""))));
    },
    open() {
      ensurePopup();
      active = this;
      ignoreScrollUntil = Date.now() + 400;
      searchInput.value = "";
      searchInput.placeholder = config.searchPlaceholder || "";
      renderList(this);
      placePopup(el);
      searchInput.focus({ preventScroll: true });
    },
  };

  el._combo = api;
  api.render();
  if (el.dataset.comboBound) return api;
  el.dataset.comboBound = "1";
  el.addEventListener("click", (event) => {
    event.preventDefault();
    const current = el._combo;
    if (!current) return;
    if (active?.el === el) {
      closeCombo();
      return;
    }
    current.open();
  });
  el.addEventListener("keydown", (event) => {
    const current = el._combo;
    if (!current) return;
    if (event.key === "Enter" || event.key === " " || event.key === "ArrowDown") {
      event.preventDefault();
      current.open();
    }
  });
  return api;
}

function escapeHtml(value) {
  return String(value)
    .replaceAll("&", "&amp;")
    .replaceAll("<", "&lt;")
    .replaceAll(">", "&gt;")
    .replaceAll('"', "&quot;");
}

function escapeAttr(value) {
  return escapeHtml(value).replaceAll("'", "&#39;");
}
