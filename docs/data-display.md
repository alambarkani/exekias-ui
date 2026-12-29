# Data display

Run `cargo run -p exekias-gallery -- "Data Grid"` for a live example. The **Data Display** section includes 15 previews with usage notes and copyable Rust. Import `egui_exekias::prelude::*` after enabling the features you need.

| Gallery entry | API | Feature |
| --- | --- | --- |
| Table | `Table` and `TableColumn` re-export the egui_extras table builder and column type for custom cells. | `tables` |
| Data Grid | `DataGrid` displays a persistent `GridModel` with sortable headers, resize handles and selection. | `tables` |
| Virtual List | `VirtualList` builds a visible range of fixed-height rows plus overscan. | Base |
| List | `List` binds an optional index to short labels. | Base |
| Avatar | `Avatar` shows initials or an image with a name label. | Base |
| Avatar Group | `AvatarGroup` limits visible portraits and lists extra names on hover. | Base |
| Chip | `Chip` toggles a Boolean. | Base |
| Tag | `Tag` labels a record. Handle clicks on a removable tag in the app. | Base |
| Timeline | `Timeline` displays time and event pairs in order. | Base |
| Calendar | `Calendar` shows a Monday-first month and edits a civil `Date`. | `calendar` |
| Description List | `DescriptionList` aligns labels and values. | Base |
| Code Block | `CodeBlock` supports plain text, basic Rust highlighting and clipboard copy. | Base |
| Markdown Viewer | `MarkdownViewer` renders trusted CommonMark with a reusable `MarkdownCache`. | `markdown` |
| Image Viewer | `ImageViewer` fits an egui image into a scrolling viewport with 25–400% zoom. | Base |
| Statistic Card | `StatisticCard` pairs an app-formatted value with an optional signed percentage and caption. | Base |

Image formats and external resources depend on loaders registered by the host. Supply alt text for images. The Markdown feature does not install network or filesystem loaders.

## Grid state

Build the model once and store it on the app. The source owns strings and lowercase search keys. Filtering scans all rows when the query changes. Rendering visits only the viewport. See [measurements](performance.md).

```rust
use egui_exekias::prelude::*;

fn records() -> GridModel {
    GridModel::new(["Collection", "Objects"], [["Attica", "418"], ["Rhodes", "97"]])
        .numeric_column(1)
}

fn show(ui: &mut egui::Ui, model: &mut GridModel) {
    let grid = DataGrid::new("collections", model).height(300.).show(ui);
    if let Some(source) = grid.activated_row {
        ui.label(&model.row(source).unwrap()[0]);
    }
}
```

Use a unique ID for each grid. Click a header to cycle through ascending, descending and source order. Numeric columns compare finite values as `f64` and place other cells last. Drag a boundary to resize. Ctrl or Cmd toggles individual rows and Shift extends from the anchor in display order. After selecting a row, use Up or Down to move and Enter to activate. Double-click also activates.

`select` takes a visible position. `visible()`, `selected()` and the grid response identify original source rows. Filtering can hide a selection. Replacing the rows clears selection and retains the filter and sort.

## Hermes Archive

Run `cargo run -p exekias-gallery --example explorer` to browse the bundled sample. On desktop, append `-- ./gallery` to inspect an actual directory. Double-click a folder or choose **Open folder**. The back button returns to the previous level.

The [example](../gallery/examples/explorer/main.rs) reads names and metadata synchronously when opening a folder. It skips symbolic links and never opens file contents or modifies entries. Large or remote directories may pause the UI. Browser builds use the sample collection.

![Hermes Archive showing the selected Drawings folder and its details](explorer.png)
