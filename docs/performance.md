# Performance

Run `cargo run --release -p exekias-gallery --features debug` to check frame intervals. They include idle time. Profile active interactions separately.

Reuse egui text and texture caches. Keep SVG colors stable during transitions to avoid a new texture for every shade. The icon browser virtualizes rows.

## Data grid

Run `cargo bench --locked -p egui_exekias --features tables --bench data_grid`. The [benchmark](../crates/egui_exekias/benches/data_grid.rs) uses three columns in an 800 × 600 point headless egui context at 1× scale with a 420-point body.

| Source rows | Scroll frame | Filter change | Numeric sort | Replace selection | Peak rows drawn |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 1,000 | 0.314 ms | 0.030 ms | 0.046 ms | 0.036 µs | 16 |
| 100,000 | 0.317 ms | 6.940 ms | 3.953 ms | 0.036 µs | 16 |

These are local release averages on Windows x64 with an AMD Ryzen 5 5600. Scrolling used 5 warm-up frames and 160 measured frames. Model operations used 80 alternating filters, 12 alternating numeric sorts and 10,000 single selections. Timings exclude model construction, windowing and GPU rendering. The benchmark checks that fewer than 30 rows render per frame at both sizes.

Virtualization limits drawing work. The model still stores the full dataset and lowercase search keys in memory. A filter change scans the data and sorting orders source indices. For large datasets, avoid reconstructing the model during rendering.

The first numeric sort stores parsed finite numbers for that column. Subsequent sorts reuse them until `replace_rows` invalidates the cache. The 12-sort average includes the first parse. This trades memory proportional to the number of sorted numeric cells for less repeated parsing.

## Utilities and virtual lists

Run `cargo bench --locked -p egui_exekias --features tables --bench data_grid --bench utilities` to reproduce both sets of measurements. The [utilities benchmark](../crates/egui_exekias/benches/utilities.rs) uses the same machine and headless viewport as the grid. Each workload has 100 warm-up iterations. These local means vary by machine and workload.

| Operation | Measured iterations | Mean |
| --- | ---: | ---: |
| Edit, undo and redo a 256-element integer vector, 64 history slots | 20,000 | 0.088 µs |
| Fallback lookup in a 1,000-key message table, locale already resolved | 100,000 | 0.045 µs |
| Replace selection and extend across 50 of 1,000 keys | 2,000 | 0.972 µs |
| Replace selection and extend across 50 of 100,000 keys | 2,000 | 11.902 µs |
| Scroll a virtual list of 1,000 labels | 200 | 0.128 ms |
| Scroll a virtual list of 100,000 labels | 200 | 0.133 ms |

Both list sizes built at most 16 rows per frame with a 420-point body and 24-point inner rows. Range selection searches the visible order for the anchor, so its cost grows with the anchor position. The benchmark asserts bounded row counts and selection size. Timings are diagnostic and carry no CI threshold.
