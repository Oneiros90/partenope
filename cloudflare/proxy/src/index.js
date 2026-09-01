/**
 * Allowlisted catalog proxy for the Partenope web app.
 * Browser talks only to this Worker (CORS). Upstream headers that Delcampe
 * requires (X-Requested-With) stay on the Worker — no browser preflight.
 *
 * GET /ebay/CategoryIDs-{IT|US|UK|DE|FR}.csv
 * GET /delcampe/{it|en_GB}/category-search-id?id=9434
 */

const EBAY_CODES = new Set(["IT", "US", "UK", "DE", "FR"]);
const UA =
  "Mozilla/5.0 (compatible; Partenope/1.0; +https://github.com/Oneiros90/partenope)";

export default {
  async fetch(request) {
    const cors = corsHeaders();

    if (request.method === "OPTIONS") {
      return new Response(null, { status: 204, headers: cors });
    }
    if (request.method !== "GET") {
      return jsonError("Method Not Allowed", 405, cors);
    }

    const url = new URL(request.url);
    if (url.pathname === "/" || url.pathname === "") {
      return new Response("partenope catalog proxy", {
        status: 200,
        headers: { ...cors, "Content-Type": "text/plain; charset=utf-8" },
      });
    }

    const target = resolveTarget(url);
    if (!target) {
      return jsonError("Not Found", 404, cors);
    }

    const upstream = await fetch(target.href, {
      method: "GET",
      headers: target.headers,
      redirect: "follow",
      cf: { cacheTtl: target.cacheTtl, cacheEverything: true },
    });

    const headers = new Headers(cors);
    headers.set("Cache-Control", `public, max-age=${target.cacheTtl}`);
    headers.set(
      "Content-Type",
      upstream.headers.get("Content-Type") || target.contentType,
    );

    return new Response(upstream.body, {
      status: upstream.status,
      statusText: upstream.statusText,
      headers,
    });
  },
};

function corsHeaders() {
  return {
    "Access-Control-Allow-Origin": "*",
    "Access-Control-Allow-Methods": "GET, OPTIONS",
    "Access-Control-Allow-Headers": "Accept",
    "Access-Control-Max-Age": "86400",
  };
}

function jsonError(message, status, cors) {
  return new Response(message, {
    status,
    headers: { ...cors, "Content-Type": "text/plain; charset=utf-8" },
  });
}

function resolveTarget(url) {
  const ebay = url.pathname.match(/^\/ebay\/CategoryIDs-([A-Z]{2})\.csv$/);
  if (ebay && EBAY_CODES.has(ebay[1])) {
    const code = ebay[1];
    return {
      href: `https://pics.ebay.com/aw/pics/pdf/us/file_exchange/CategoryIDs-${code}.csv`,
      headers: {
        "User-Agent": UA,
        Accept: "text/csv, text/plain, */*;q=0.8",
      },
      cacheTtl: 86400,
      contentType: "text/csv; charset=utf-8",
    };
  }

  const delcampe = url.pathname.match(
    /^\/delcampe\/(it|en_GB)\/category-search-id$/,
  );
  const id = (url.searchParams.get("id") || "").trim();
  if (delcampe && /^\d+$/.test(id)) {
    const lang = delcampe[1];
    const referer =
      lang === "it"
        ? "https://www.delcampe.net/it/collezionismo/category-id"
        : "https://www.delcampe.net/en_GB/collectables/category-id";
    return {
      href: `https://www.delcampe.net/${lang}/category-search-id?id=${id}`,
      headers: {
        "User-Agent": UA,
        "X-Requested-With": "XMLHttpRequest",
        Accept:
          "application/json, text/javascript, text/html;q=0.9, */*;q=0.8",
        Referer: referer,
        "Accept-Language": "it-IT,it;q=0.9,en-GB;q=0.8,en;q=0.7",
      },
      cacheTtl: 3600,
      contentType: "application/json; charset=utf-8",
    };
  }

  return null;
}
