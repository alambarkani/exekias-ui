use egui::{Frame, Ui};
use egui_exekias::{icons::Lucide, prelude::*};

pub trait Demo: Default + 'static {
    const NAME: &'static str;
    const SUBTITLE: &'static str;
    fn content(&mut self, ui: &mut Ui);
}

struct Window<D>(D);
impl<D: Demo> eframe::App for Window<D> {
    fn ui(&mut self, ui: &mut Ui, _: &mut eframe::Frame) {
        let c = Theme::current(ui).colors;
        ResizablePanel::top("header")
            .exact_size(60.)
            .frame(
                Frame::new()
                    .fill(c.sidebar)
                    .inner_margin(egui::Margin::symmetric(22, 0)),
            )
            .show(ui, |ui| {
                ui.horizontal_centered(|ui| {
                    ui.add(
                        Lucide::Amphora
                            .size(26.)
                            .color(egui::Color32::from_rgb(230, 145, 92)),
                    );
                    ui.label(Type::H3.text(D::NAME));
                    if ui.available_width() > 340. {
                        ui.add(Lucide::ChevronRight.size(15.).color(c.muted));
                        ui.weak(D::SUBTITLE);
                    }
                });
            });
        egui::CentralPanel::default()
            .frame(Frame::new().fill(c.background).inner_margin(20))
            .show(ui, |ui| self.0.content(ui));
    }
}
fn create<D: Demo>(cc: &eframe::CreationContext<'_>) -> Box<dyn eframe::App> {
    egui_exekias::install(&cc.egui_ctx, Theme::new(Scheme::Midnight));
    Box::new(Window(D::default()))
}
#[cfg(not(target_arch = "wasm32"))]
pub fn run<D: Demo>() -> eframe::Result {
    eframe::run_native(
        D::NAME,
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default()
                .with_inner_size([960., 720.])
                .with_min_inner_size([360., 430.]),
            ..Default::default()
        },
        Box::new(|cc| Ok(create::<D>(cc))),
    )
}
#[cfg(target_arch = "wasm32")]
#[path = "../../src/web.rs"]
mod web;
#[cfg(target_arch = "wasm32")]
pub fn run<D: Demo>() -> eframe::Result {
    web::start(Box::new(|cc| Ok(create::<D>(cc))));
    Ok(())
}
