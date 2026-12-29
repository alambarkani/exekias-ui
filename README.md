# Exekias UI

A Rust component library for egui 0.38, named after the Greek vase painter Exekias. The gallery includes 124 examples spanning actions, forms, layout, navigation, feedback, overlays, data display, charts, editor tools and utilities. The crates are local and unpublished.

![Exekias UI component explorer](docs/snapshots/desktop.png)

## Run the gallery

Use stable Rust. The workspace declares Rust 1.95 as its minimum and uses edition 2024. Run from the workspace root.

```sh
cargo run -p exekias-gallery
```

See the [0.1.0 release notes](docs/release.md) for package details, browser checks and snapshots.

Try [Iris Chat](docs/chat.png) with `cargo run -p exekias-gallery --example chat` or [Apollo Library](docs/media_library.png) with `cargo run -p exekias-gallery --example media_library`. Both run locally and reset on exit.

Run `cargo run -p exekias-gallery --example board` to try the [project board and utilities](docs/utilities.md), including drag and drop, undo, shortcuts and Greek localization.

Try the [dockable editors](docs/editor.md) with `cargo run -p exekias-gallery --example game_editor` or `cargo run -p exekias-gallery --example ide`. Both remember panel layouts when storage is available. Project edits stay in memory.

Run `cargo run -p exekias-gallery -- "Stacked Bar Chart"` to try the 12 [interactive charts](docs/charts.md). Enable the optional `charts` feature to use them in your app.

Run `cargo run -p exekias-gallery --example explorer` for the read-only file explorer. See [data display](docs/data-display.md) for the 15 new examples, optional `tables` and `markdown` features, and [grid benchmarks](docs/performance.md).

Run `cargo run -p exekias-gallery --example dashboard` for the [project dashboard](docs/application-structure.md). Its sample data resets on exit.

See [actions and forms](docs/actions-and-forms.md) for the control catalog, optional calendar and file picker features, and a [settings example](gallery/examples/settings.rs). Run it with `cargo run -p exekias-gallery --example settings`.

Press Ctrl+K or Command+K to search and Enter to open the first match. Pick a component, edit its properties and copy the resulting Rust example. Toggle the right panel from the toolbar. Below 900 points, use the menu and expand Properties above the preview. The Preview theme selector applies a local palette and updates the snippet. In Colors, edit all 16 tokens, exchange themes as JSON or copy a complete Rust theme. See Diagnostics for contrast checks.

For the web version, install [Trunk](https://trunkrs.dev/) and run these commands.

```sh
rustup target add wasm32-unknown-unknown
cd gallery
trunk serve
```

## Use in an existing app

Adjust the relative path for your project.

```toml
[dependencies]
egui = "0.38.1"
egui_exekias = { path = "../egui_library/crates/egui_exekias" }
```

Call `egui_exekias::install(&cc.egui_ctx, Theme::dark())` once during eframe app creation. To keep existing font definitions, set `default-features = false`. Enable the optional `serde` feature to serialize themes, variants and sizes.

```rust
use egui_exekias::prelude::*;

#[derive(Default)]
struct Preferences {
    name: String,
    updates: bool,
}

impl Preferences {
    fn show(&mut self, ui: &mut egui::Ui) -> bool {
        Card::new().show(ui, |ui| {
            ui.add(TextInput::new(&mut self.name, "Display name"));
            ui.add(Switch::new(&mut self.updates).label("Automatic updates"));
            ui.add_enabled(
                !self.name.trim().is_empty(),
                Button::new("Save changes").icon(icons::SAVE),
            ).clicked()
        }).inner
    }
}
```

Form snippets in the gallery include starter variables. Move those variables into application state to retain edits between frames.

## Development

```sh
cargo fmt --all --check
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
cargo test --locked --workspace --all-features
cargo test --locked -p exekias-gallery --examples
cargo check --locked -p egui_exekias --no-default-features
cargo build --locked --workspace --target wasm32-unknown-unknown
cargo doc --workspace --no-deps --all-features
```

Read the [architecture](docs/architecture.md), [design system](docs/design-system.md), [component guidelines](docs/component-guidelines.md) and [roadmap](docs/roadmap.md).

## License

Exekias UI code is available under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE). Bundled assets have [separate notices](THIRD-PARTY.md).
