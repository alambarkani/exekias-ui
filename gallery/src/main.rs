//! Native and browser launchers for the Exekias UI gallery.
mod app;
mod foundations;
mod sample;
mod tokens;
mod workspace;
use app::Gallery;

#[cfg(not(target_arch = "wasm32"))]
fn main() -> eframe::Result {
    eframe::run_native(
        "Exekias UI",
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default()
                .with_inner_size([1280., 840.])
                .with_min_inner_size([420., 500.]),
            ..Default::default()
        },
        Box::new(|cc| Ok(Box::new(Gallery::new(cc)))),
    )
}

#[cfg(target_arch = "wasm32")]
mod web;
#[cfg(target_arch = "wasm32")]
fn main() {
    web::start(Box::new(|cc| Ok(Box::new(Gallery::new(cc)))))
}
mod controls;
mod showcase;
mod snippets;
#[cfg(test)]
mod tests;
