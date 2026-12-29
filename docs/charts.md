# Charts

Run `cargo run -p exekias-gallery -- "Stacked Bar Chart"` to open the gallery. The **Charts** section has 12 live examples, an inspector and copyable Rust.

![Stacked bar chart with six monthly totals and three layers in the Exekias gallery](charts.png)

## Enable charts

Add `charts` to the feature list for your local dependency. The gallery enables this feature. The main library leaves it off by default.

```toml
[dependencies]
egui = "0.38.1"
egui_exekias = { path = "../egui_library/crates/egui_exekias", features = ["charts"] }
```

Use `egui_exekias::prelude::*` or depend directly on `egui_exekias_charts` and import `Chart`, `Series` and `Candle` from that crate. The renderer uses egui shapes and the nearest Exekias theme.

```rust
use egui_exekias::prelude::*;

fn collection(ui: &mut egui::Ui) {
    let plot = Chart::stacked_bar(&[
        Series::new("Ceramics", &[20., 30., 18.]),
        Series::new("Coins", &[8., 10., 14.]),
    ])
    .title("New objects")
    .labels(&["Jan", "Feb", "Mar"])
    .height(260.)
    .show(ui);

    if let Some(item) = plot.selected {
        ui.label(item.description);
    }
}
```

## Choose a plot

| Constructor | Input and scale |
| --- | --- |
| `Chart::line` | Equally spaced values. Non-finite samples break the line. |
| `Chart::area` | Equally spaced values with a fill to zero, including signed changes. |
| `Chart::bar` | One signed value per category. |
| `Chart::stacked_bar` | Named `Series` layers aligned by index. Positive and negative contributions accumulate separately. |
| `Chart::pie` | Positive weights. The legend shows percentages when space permits. |
| `Chart::donut` | Positive weights with a central total when space permits. |
| `Chart::scatter` | Numeric `[x, y]` pairs with independently scaled axes. |
| `Chart::histogram` | Raw samples and a bin count clamped to 1–512. Only the final interval includes its upper endpoint. |
| `Chart::heatmap` | Borrowed rows of values. Low to high intensity spans the finite minimum and maximum. Missing cells stay blank. |
| `Chart::radar` | Three or more finite nonnegative values in comparable units. The maximum sets the outer radius. |
| `Chart::sparkline` | A compact trend without axes. The default height is 56 points. |
| `Chart::candlestick` | `Candle::new(open, high, low, close)` in time order. Both open and close must lie within the interval. |

Use short category labels. `row_labels` names heatmap rows. `grid(false)` hides reference lines while retaining the bar baseline. `palette` accepts a repeating slice of egui colors. Candlesticks use the theme's success and destructive colors.

## Inspect values

Hover a mark to read its value. Click to select, then use the arrow keys to step through valid marks. Home and End jump to the first and last marks. Escape or clicking empty space clears the selection. Set `interactive(false)` for a decorative chart.

`show` returns a native response and optional hovered and selected items. Use `response.changed()` to react to selection changes. Items carry zero-based source indices, including the layer or matrix row in `series`. Histogram indices identify computed bins. Scatter reports y and candlesticks report the close in `value`. The description includes the other coordinates or prices. Use `ui.add(chart)` when you only need the native response.

Selection is temporary and tied to the egui widget ID and data indices. Wrap charts in `ui.push_id` with a stable key when reordering them. Change that key when replacing a dataset whose indices have different meanings. For dense streams, aggregate samples before drawing. The renderer builds geometry and hit targets for the supplied data each frame.
