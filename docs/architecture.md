# Architecture

| Package | Responsibility |
| --- | --- |
| egui_exekias_core | Semantic tokens, scoped theme lookup, typography, font installation and motion |
| egui_exekias_icons | Lucide reexports and SVG loader registration |
| egui_exekias_charts | Optional plot builders, scale calculation, painting and interaction |
| egui_exekias_editor | Editor widgets, graph and gradient models, application command input |
| egui_exekias | Public prelude, controls, composition and initialization |
| exekias-gallery | eframe consumer, examples, inspector, persistence and code generation |

The library depends directly on egui. The gallery selects eframe and Glow. Feature flags isolate the calendar and platform file chooser. The actions and forms modules expose the controls through the public prelude. Embedding applications choose their own renderer and storage.

Widgets borrow application values for one frame. Return egui responses, mark a mutation with `mark_changed`, and use `response.id` to separate animation channels. Give repeated items stable IDs with `ui.push_id` when reordering them. Card returns the result of its closure and its container response.

Global theme tokens live in context data. Local tokens use an egui UI stack tag, so nested layouts see the nearest override and siblings remain isolated. Applying a theme also updates native styles. Apply it at startup or request a repaint after a live change.

## Gallery

`app.rs` owns navigation and settings. `sample.rs` defines configurable examples and derives code from the same settings. `workspace.rs` lays out previews and controls. `foundations.rs` hosts token and asset tools. `CodeBlock::rust` highlights the generated Rust subset.

eframe persists settings and panel dimensions. Text typed in the sample input, search filters, temporary JSON and click counts are transient. The Phase 2 previews in `controls.rs` keep demo data separate from persistent preferences. The Rust examples in `snippets.rs` include starting values and omit private user input. The gallery's debug feature adds frame interval reporting.

See [decision 001](decisions/001-composition.md) for the widget model.


## Application structure

The layout module shares clipped regions between SplitView and AspectRatio. Navigation separates indexed destinations, command filtering and tree selection. Feedback separates transient messages from their retained history. Dialog, Drawer, Sheet and ConfirmationDialog share one modal implementation.

The Phase 3 gallery builds snippets from the actual example function bodies in `gallery/src/showcase`. Each example has a top-level function, a catalog entry, a source mapping and preview bindings. Keep the outer function braces on their own closing line so the gallery can extract the body. Test the new page at desktop and narrow widths. See [application structure](application-structure.md) for the supported controls and native egui reexports.

## Charts

The optional `charts` feature reexports `egui_exekias_charts` through the main crate. The chart crate depends on egui and the core theme package. The canvas resolves theme tokens and bounds. Cartesian and radial renderers emit egui shapes and matching hit targets. Shared interaction code tracks the source indices of the selected mark in temporary egui memory. See [charts](charts.md) for the data contracts.

## Docking and editor tools

The main crate's optional `docking` feature adapts egui_dock to Exekias themes. The separate `egui_exekias_editor` crate depends on the main crate with defaults disabled. It reuses the tree, icon controls and Rust highlighter. Applications supply the model and interpret console input, graph connections and scene changes. Both [editor examples](editor.md) share the layout shell under `gallery/examples/studio`.

## Application utilities

The [utilities](utilities.md) are part of the main crate. The grid shares stable-key selection with custom lists. The gallery uses the same breakpoint and shortcut helpers as consumer applications. `SavedLayout` requires both `docking` and `serde`. It carries a versioned dock arrangement, while eframe storage belongs to the example host. The project board owns its history and translations.
