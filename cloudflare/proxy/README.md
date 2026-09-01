# Partenope catalog proxy

Cloudflare Worker used by the **web** app so the browser never calls Delcampe or `pics.ebay.com` (no CORS). Desktop still fetches those URLs directly.

Not a generic proxy: only File Exchange category CSVs and Delcampe `category-search-id`.

Paste `src/index.js` into the Worker in the Cloudflare dashboard. Live URL must match `CATALOG_PROXY` in `src/categories.js` (`https://partenope.kfy87mhgh8.workers.dev`).

## Routes

| Worker | Upstream |
| --- | --- |
| `GET /ebay/CategoryIDs-{IT\|US\|UK\|DE\|FR}.csv` | `https://pics.ebay.com/aw/pics/pdf/us/file_exchange/CategoryIDs-*.csv` |
| `GET /delcampe/{it\|en_GB}/category-search-id?id=9434` | `https://www.delcampe.net/{it\|en_GB}/category-search-id?id=9434` (adds `X-Requested-With`) |
