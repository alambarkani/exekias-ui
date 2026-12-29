//! Reproducible headless grid timings, excluding model construction and GPU submission.
use egui_exekias::prelude::*;
use std::{hint::black_box, time::Instant};

fn measure(repetitions: usize, mut job: impl FnMut(usize)) -> f64 {
    let start = Instant::now();
    for n in 0..repetitions {
        job(n);
    }
    start.elapsed().as_secs_f64() * 1e6 / repetitions as f64
}

fn main() {
    for size in [1_000, 100_000] {
        let ctx = egui::Context::default();
        egui_exekias::install(&ctx, Theme::default());
        let mut model = GridModel::new(
            ["Project", "Status", "Files"],
            (0..size).map(|n| {
                [
                    format!("Project {n:06}"),
                    if n % 3 == 0 {
                        "Active".to_owned()
                    } else {
                        "Archived".to_owned()
                    },
                    ((n * 37) % size).to_string(),
                ]
            }),
        )
        .numeric_column(2);
        let filter = measure(80, |i| {
            model.set_filter(if i % 2 == 0 { "active" } else { "archived" })
        });
        model.set_filter("");
        let sort = measure(12, |i| {
            model.set_sort(Some((
                2,
                if i % 2 == 0 {
                    SortDirection::Ascending
                } else {
                    SortDirection::Descending
                },
            )))
        });
        let select = measure(10000, |n| {
            black_box(model.select(n % size, SelectionMode::Replace));
        });
        let mut max_rows = 0;
        let mut render = |n: usize| {
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(800., 600.),
                )),
                ..Default::default()
            };
            ctx.run_ui(input, |ui| {
                let result = DataGrid::new("bench", &mut model)
                    .height(420.)
                    .scroll_offset(((n * 131) % size) as f32 * 30.)
                    .show(ui);
                max_rows = max_rows.max(result.rendered_rows);
            })
            .drop_without_applying_deltas();
        };
        for n in 0..5 {
            render(n);
        }
        let scroll = measure(160, render);
        println!(
            "{size} rows | scroll {scroll:.2} us | filter {filter:.2} us | sort {sort:.2} us | select {select:.3} us | peak rendered rows {max_rows}"
        );
        assert!((1..30).contains(&max_rows));
    }
}
