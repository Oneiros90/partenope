# Partenope

Desktop converter from **Delcampe CSV** to **eBay File Exchange CSV**. Built with Rust and Tauri 2 for macOS and Windows.

The UI follows the system language and ships **English** and **Italian**. Any other locale falls back to English.

Use it in the browser at [https://oneiros90.github.io/partenope/](https://oneiros90.github.io/partenope/), or install the desktop app from [Releases](https://github.com/Oneiros90/partenope/releases).

## Usage

1. Launch Partenope
2. Load the CSV exported from Delcampe
3. Fill in the selling settings (location, shipping, returns)
4. Export the eBay CSV
5. Open the eBay upload page (the button follows the selected site, e.g. [eBay.it](https://www.ebay.it/sh/reports)) and upload the file

Delcampe exports with either **semicolon** or **comma** as the field separator; both are accepted. The eBay file is always comma-separated (File Exchange on eBay.it rejects semicolon headers). Picture URLs are joined with `|` — never `;`, which eBay rejects.

## Development

```bash
npm install
npm run tauri dev
```

Converter tests:

```bash
npm test
```

Local build:

```bash
npm run tauri build
```

On a Mac this produces `.app` / `.dmg`. Windows installers are built by GitHub Actions (`.github/workflows/build.yml`) or on a Windows machine.

Bump the version (rewrites `package.json`, `tauri.conf.json`, `Cargo.toml`, lockfiles, then commits and tags):

```bash
node tools/bump.mjs patch          # or minor / major / 0.2.2
node tools/bump.mjs patch --push   # also push branch + tag
```

Pushing a version tag (`v0.1.0`, `v0.2.0`, …) builds macOS, Windows, and the WASM web app, publishes a [GitHub Release](https://github.com/Oneiros90/partenope/releases) with the `.dmg`, `.exe`, `.msi`, and a `partenope-web.zip`, and deploys the web build to GitHub Pages. A manual **Run workflow** from the Actions tab produces downloadable artifacts and updates Pages, but does not create a Release.

Web locally (requires [`wasm-pack`](https://rustwasm.github.io/wasm-pack/)):

```bash
npm run web
```

This compiles the WASM crate and starts a Vite dev server with hot-reload at [http://localhost:1420](http://localhost:1420). Category names on the web go through a [Cloudflare Worker](cloudflare/proxy/README.md) (`https://partenope.kfy87mhgh8.workers.dev`) so the browser does not hit Delcampe or eBay CORS. To rebuild WASM only (after Rust changes, while the server is already running):

```bash
npm run wasm
```
