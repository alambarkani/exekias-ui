//! Headless timings for frequently repeated application operations.
use egui_exekias::prelude::*;
use std::{hint::black_box, time::Instant};
fn measure<T>(name: &str, count: usize, mut work: impl FnMut(usize) -> T) {
    for i in 0..100 {
        black_box(work(i));
    }
    let start = Instant::now();
    for i in 0..count {
        black_box(work(i));
    }
    println!(
        "{name}: {:.3} us/op",
        start.elapsed().as_secs_f64() * 1e6 / count as f64
    );
}
fn main() {
    let mut history = History::new(vec![0usize; 256], 64);
    measure("edit + undo + redo, 256 keys", 20_000, |i| {
        history.edit(|data| data[i % 256] += 1);
        history.undo();
        history.redo()
    });
    let mut catalog = Messages::new("en");
    catalog.add(
        "en",
        (0..1000).map(|n| (format!("label-{n}"), format!("Item {n}"))),
    );
    catalog.add("el", [("save", "Αποθήκευση")]);
    let language = catalog.language("el-GR");
    measure("fallback lookup, 1000 keys", 100_000, |_| {
        language.text(black_box("label-725"))
    });
    let ctx = egui::Context::default();
    egui_exekias::install(&ctx, Theme::default());
    for count in [1000, 100_000] {
        let order: Vec<_> = (0..count).collect();
        let mut selection = Selection::default();
        measure(&format!("range of 50, {count} keys"), 2000, |i| {
            let index = (i * 97) % (count - 50);
            selection.select(&order, index, SelectionMode::Replace);
            selection.select(&order, index + 49, SelectionMode::Range);
            selection.items().len()
        });
        assert_eq!(selection.items().len(), 50);
        let mut peak = 0;
        measure(&format!("virtual list frame, {count} rows"), 200, |i| {
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(800., 600.),
                )),
                ..Default::default()
            };
            ctx.run_ui(input, |ui| {
                let rows = VirtualList::new(count, 24.)
                    .height(420.)
                    .scroll_offset(((i * 379) % count) as f32 * 27.)
                    .show(ui, |ui, index| {
                        ui.label(format!("Record {index}"));
                    });
                peak = peak.max(rows.len());
            })
            .drop_without_applying_deltas();
        });
        println!("Peak rows {peak}");
        assert!((1..=20).contains(&peak));
    }
}
