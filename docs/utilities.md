# Utilities and performance

Run `cargo run -p exekias-gallery --example board` for Athena Board or open the **Utilities** group in the gallery. The eight previews have copyable Rust snippets. Import `egui_exekias::prelude::*`. Only saved dock layouts need optional features.

![Athena Board with exhibition tasks in three columns](board.png)

## Athena Board

Add a task with Enter or **Add task**. Drag its title between columns or use the arrows on the card. The copy button sends the title to the host clipboard. Undo with Ctrl/Cmd+Z and redo with Ctrl/Cmd+Shift+Z. While editing the draft, those shortcuts belong to the text field. The buttons remain available for board history.

English and Greek switch the interface labels. Task text stays as entered. The three columns stack vertically below 790 points of available content width. Task changes are in memory and reset on exit. See the [board UI](../gallery/examples/board/main.rs) and [task model](../gallery/examples/board/model.rs).

## Input and editing

| Utility | How to use it |
| --- | --- |
| `drag_source` and `drop_zone` | Supply a stable source key and a typed payload. Apply the returned payload after rendering all targets. Include a button or keyboard alternative. |
| `History<T>` | Keep a bounded series of owned states. Use `edit` for one logical action or commit an externally prepared value. Duplicate commits preserve redo. Use `reset` when switching documents. |
| `Clipboard` | Send text or an egui image to the host. Request paste for a focused destination. Custom widgets can consume `ClipboardEvent` with `take`. Native text editors process clipboard events themselves. |
| `Shortcut` | Match exact modifiers and consume a non-repeated press once. Use `command` for Ctrl/Cmd. Call `while_editing(true)` only for commands that should override text input. |
| `Selection<K>` | Pass stable keys in current display order and a visible position. Shift extends a range. Ctrl/Cmd toggles a key. Use `retain` after deletion, with all remaining IDs including filtered ones. |

Clipboard support depends on the host. A copy or paste request does not confirm platform access. Browser integrations may require a direct paste gesture.

```rust
use egui_exekias::prelude::*;

fn edit(ui: &mut egui::Ui, history: &mut History<Vec<String>>) {
    if ui.button("Add row").clicked() {
        history.edit(|rows| rows.push(String::from("New row")));
    }
    let undo = Shortcut::command(egui::Key::Z);
    if ui.add_enabled(history.can_undo(), egui::Button::new("Undo")).clicked()
        || undo.consume(ui)
    {
        history.undo();
    }
    for row in history.current() {
        ui.label(row);
    }
}
```

History clones the current value for `edit`. Use small snapshots or shared immutable data for large documents. Commit a continuous gesture on release to avoid filling history with intermediate values.

## Layout and language

`Breakpoints::default().current(ui)` uses the current container width in logical points. Compact covers widths below 600, Medium begins at 600 and Wide begins at 900. Use `Breakpoints::new(medium, wide)` for a component with different space requirements.

`Messages` holds application translations. Build the catalog once and resolve a `Language` per panel. Lookup tries the exact locale, its parent tags, the fallback locale and its parents, then returns the key. Locale tags ignore case and accept underscores. Unknown placeholders stay visible. The helper substitutes named values once. Plural rules, date and number formatting remain application responsibilities.

```rust
use egui_exekias::prelude::*;

let mut messages = Messages::new("en");
messages.add("en", [("items", "Items: {n}")]);
messages.add("el", [("items", "Αντικείμενα: {n}")]);
let language = messages.language("el-GR");
assert_eq!(language.format("items", &[("n", "3")]), "Αντικείμενα: 3");
```

## Saved layouts

Enable `docking` and `serde` on `egui_exekias`. `SavedLayout::capture` clones a `DockState<String>` with a workspace name and schema version. Serialize it using your application storage. Restore with the same name, version and a default arrangement containing every valid tab ID. Mismatched versions, unknown or repeated panels and empty arrangements fall back to the default. Closed tabs stay closed when restoring a compatible layout. Use trusted local application storage.

[The shared studio shell](../gallery/examples/studio/mod.rs) demonstrates eframe save and restore. **Reset layout** returns to the initial arrangement. The [gallery example](../gallery/src/showcase/utilities.rs) uses egui's persisted data map instead. Persistence across sessions requires the host to save that map.

See [performance measurements](performance.md) for snapshot history, selection, message lookup, lists and grids.
