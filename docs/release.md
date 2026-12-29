# Exekias UI 0.1.0 release candidate

Prepared 29 December 2026. The five crates are unpublished. Use the [workspace instructions](../README.md) for local integration.

## Highlights

- 124 interactive component examples and eight foundation pages in a native and WebAssembly gallery.
- Edit 16 colors, radius, density, disabled opacity and motion preferences. Exchange themes as JSON or copy the whole Rust expression. Each preview can use a local palette while retaining the gallery's density and motion settings.
- [Iris Chat](chat.png) keeps separate drafts and histories across three rooms. [Apollo Library](media_library.png) demonstrates search, favorites and a zoomable viewer with six original SVG prints. Both demos keep changes in memory.
- The [accessibility review](accessibility.md) covers palette contrast, validation feedback, keyboard interactions, scoped themes and zoom.

## API and packages

Edition 2024, Rust 1.95 minimum, egui 0.38.1. Start with `egui_exekias::prelude::*` and call `egui_exekias::install` during app creation. Applications own their data, renderer and persistence. Gallery state and example models are outside the public library API.

| Package in dependency order | Public role |
| --- | --- |
| [egui_exekias_core](../crates/egui_exekias_core/README.md) | Themes, typography, contrast, motion and optional fonts |
| [egui_exekias_icons](../crates/egui_exekias_icons/README.md) | Lucide SVGs and loader registration |
| [egui_exekias_charts](../crates/egui_exekias_charts/README.md) | Twelve plots and chart interaction |
| [egui_exekias](../crates/egui_exekias/README.md) | Components, utilities and the public prelude |
| [egui_exekias_editor](../crates/egui_exekias_editor/README.md) | Editor controls and models |

The main crate defaults to `fonts`. Enable `calendar`, `file-dialog`, `tables`, `markdown`, `charts`, `docking` or `serde` as needed. Saved docking layouts require both `docking` and `serde`. The editor is a separate dependency. Each package includes a README and both license texts. The core and icons packages carry their respective [asset notices](../THIRD-PARTY.md).

## Verification

Run the [development checks](../README.md#development) from the workspace root. The local Windows run passed 73 tests including doctests and examples. All 124 default snippets and their scoped variants compiled, along with the Rust theme export. The workspace also passed the minimum Rust version check.

```powershell
cargo +1.95.0 check --locked --workspace --all-features --all-targets
./scripts/check-packages.ps1
```

Cargo also verified all five packages with registry access using `cargo package --locked --workspace --exclude exekias-gallery --allow-dirty --all-features`.

The PowerShell check packages all five crates, checks required files and runs the 59 library tests and doctests from unpacked archives. Its temporary workspace resolves sibling dependencies from those archives. This also supports offline use with cached dependencies, where Cargo 1.100.1's built-in workspace package verification reported a missing hash for the unpublished core crate.

### Assemble the release bundle

Run `./scripts/prepare-release.ps1` in PowerShell 7 from the workspace root. It runs the package tests, bundles the workspace and the five archives, and verifies the archived packages against their original SHA-256 hashes. Find the ZIP and its external checksum in `target/releases/0.1.0/`. The ZIP includes a separate `SHA256SUMS` for the crates. This command performs no uploads.

### Browser interactions and snapshots

Use PowerShell, Node.js, Edge and Rust with the WebAssembly target. Install the test tools under the ignored target directory. Match the CLI version to wasm-bindgen in Cargo.lock.

```powershell
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.131 --locked --root target/web-tools --debug
npm install --prefix target/web-tools playwright-core@1.66.1 --no-audit --no-fund --ignore-scripts
cargo build --locked -p exekias-gallery --target wasm32-unknown-unknown
./target/web-tools/bin/wasm-bindgen.exe --target web --no-typescript --out-dir target/web-test --out-name gallery target/wasm32-unknown-unknown/debug/exekias-gallery.wasm
node scripts/web-test.mjs
```

The test serves the gallery on loopback, toggles a switch, checks the inspector, searches by keyboard and opens narrow navigation. It compares [desktop](snapshots/desktop.png) and [narrow](snapshots/narrow.png) captures at device scale 1. It fails when at least 0.5% of pixels differ by over 24 levels in any RGB channel. Inspect `target/screenshots` on failure. For intentional changes, use `node scripts/web-test.mjs --capture`, review both images and copy the approved files into `docs/snapshots`.

## Before publishing

At 22:37 UTC on 29 December 2026 the crates.io API returned HTTP 404 for the exact names [core](https://crates.io/api/v1/crates/egui_exekias_core), [icons](https://crates.io/api/v1/crates/egui_exekias_icons), [charts](https://crates.io/api/v1/crates/egui_exekias_charts), [components](https://crates.io/api/v1/crates/egui_exekias) and [editor](https://crates.io/api/v1/crates/egui_exekias_editor). This check reserves nothing. Repeat it immediately before publishing.

Complete the manual screen-reader review. Browser automation covered Edge on Windows only. Once a public repository URL is available, add it to the package metadata. Publish only with explicit authorization in the order above, waiting for dependencies to appear in the registry between steps.
