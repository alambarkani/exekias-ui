# Docking and editor tools

Open the gallery with `cargo run -p exekias-gallery -- "Dock Space"`. The **Editor** section contains a docking example and 14 editor tools. Each page includes a Rust snippet and a reset control.

## Run the examples

```sh
cargo run -p exekias-gallery --example game_editor
cargo run -p exekias-gallery --example ide
```

Both examples use sample data in memory. Drag tabs to regroup them, drop a tab near a pane edge to split, or drag it outside a pane to float it. **Reset layout** restores closed panels and the initial splits without clearing project edits. The [saved layout](utilities.md) is restored on startup when eframe storage is available. Project edits are discarded on exit.

### Helios Studio

Select a body in the hierarchy or drag it in the scene. Open Layers to change stacking order, visibility or locking. The inspector edits a 3D transform. The 2D preview uses X/Y translation, Z rotation and X for uniform scale.

Scrub the timeline to change the day. The three keyframes control the start, peak and end of the sun's color transition. Edit the color ramp under Gradient. The Curve tab shapes orbital motion using the Bézier path's y coordinate. In Graph, select a right port and then a left port to remove or restore an orbital connection. Both links must be present for the bodies to move. Drag the minimap viewport to pan.

![Helios Studio scene editor with docking, timeline and inspector](game-editor.png)

### Athena IDE

Choose either Rust source buffer in Project. Edit it in Source or open Outline to see top-level declarations detected by a simple line scan. In Console, try `stats`, `help` or `clear`. This example never compiles or runs edited code, writes files or invokes the system shell.

![Athena IDE with an editable Rust buffer and local console](ide.png)

## Add to a project

Adjust the paths to your workspace. Docking and editor tools are independent. Enable `docking` for the layout and add the editor crate for the widgets you need.

```toml
[dependencies]
egui = "0.38.1"
egui_exekias = { path = "../egui_library/crates/egui_exekias", features = ["docking"] }
egui_exekias_editor = { path = "../egui_library/crates/egui_exekias_editor" }
```

Keep a `DockState` in your app. Use unique tab keys that stay stable when titles change. Render the workspace in a bounded region such as a central panel. Each tab supplies its own scrolling.

```rust
use egui_exekias::prelude::*;
use egui_exekias_editor::CodeEditor;

fn initial_layout() -> DockState<&'static str> {
    let mut layout = DockState::new(vec!["Source"]);
    layout.main_surface_mut().split_right(DockNode::root(), 0.7, vec!["Details"]);
    layout
}

fn show(ui: &mut egui::Ui, layout: &mut DockState<&'static str>, text: &mut String) {
    DockSpace::new("project", layout).closeable(false).show(
        ui,
        |title| (*title).into(),
        |ui, tab| match *tab {
            "Source" => { ui.add(CodeEditor(text)); }
            _ => { ui.label(format!("{} lines", text.lines().count())); }
        },
    );
}
```

The gallery disables floating in its constrained preview. Applications can use the reexported `egui_exekias::dock` module for the full egui_dock API. Enabling both `serde` and `docking` adds serialization support for compatible tab types. The host controls when and where layouts are saved.

## Tool contracts

| Tool | State and interaction |
| --- | --- |
| Inspector | Expandable section with a closure for custom controls. Use a distinct UI scope for repeated titles. |
| Hierarchy | Borrowed tree with stable keys. Search also visits collapsed children. |
| AssetBrowser | Name and Lucide icon pairs. Filtering preserves source indices. |
| LogViewer | Chronological severity and message pairs with text and error filters. |
| Console | Enter submits a trimmed line to the host. Up and Down recall the last 100 commands. Output retains 512 entries. |
| CodeEditor | Mutable Rust string with native undo, Tab indentation and basic highlighting. |
| NodeGraph | Normalized node positions with directed links by index. Drag nodes or focus them and use arrows. The host defines graph evaluation. |
| TimelineEditor | Playhead and mutable key times in the unit interval. Drag keys independently or click a key to seek. |
| CurveEditor | Two draggable Bézier handles. Sample by parameter with fixed endpoints at (0, 0) and (1, 1). |
| GradientEditor | Click the ramp to insert an interpolated stop. Select a handle to change color, move or remove interior stops. |
| VectorEdit | Draggable numeric components backed by a mutable slice. |
| TransformEdit | Position, Euler rotation in degrees and scale. Reset restores identity. |
| LayerList | Stable IDs and a front-to-back slice. The host applies locks and visibility. |
| Minimap | Normalized points and a draggable view rectangle clamped to scene bounds. |

See the [shared docking shell](../gallery/examples/studio/mod.rs), [IDE](../gallery/examples/ide.rs) and [game editor](../gallery/examples/game_editor.rs) for complete integrations.
