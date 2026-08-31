# Partenope

Desktop converter from **Delcampe CSV** to **eBay File Exchange CSV**. Built with Rust and Tauri 2 for macOS and Windows.

The UI follows the system language and ships **English** and **Italian**. Any other locale falls back to English.

## Usage

1. Launch Partenope
2. Load the CSV exported from Delcampe
3. Fill in the selling settings (location, shipping, returns)
4. Export the eBay CSV
5. Open the eBay upload page (the button follows the selected site, e.g. [eBay.it](https://www.ebay.it/sh/reports)) and upload the file

Delcampe exports with either **semicolon** or **comma** as the field separator; both are accepted. For eBay Italy, Germany, and France the generated file uses a semicolon delimiter, as required by those File Exchange sites. Picture URLs are joined with `|` — never `;`, which eBay rejects.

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

Pushing a version tag (`v0.1.0`, `v0.2.0`, …) builds both platforms and publishes a [GitHub Release](https://github.com/Oneiros90/partenope/releases) with the `.dmg`, `.exe`, and `.msi` attached. A manual **Run workflow** from the Actions tab only produces downloadable artifacts, not a Release.
