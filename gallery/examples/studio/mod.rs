use egui::{Align, Frame, Layout, Ui};
use egui_exekias::{icons::Lucide, prelude::*};

pub type LayoutState = DockState<String>;
pub trait Project: Default + 'static {
    const NAME: &'static str;
    fn layout() -> LayoutState;
    fn pane(&mut self, ui: &mut Ui, pane: &str);
}
struct Studio<P> {
    project: P,
    layout: LayoutState,
}
impl<P: Project> eframe::App for Studio<P> {
    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        eframe::set_value(
            storage,
            P::NAME,
            &SavedLayout::capture(P::NAME, 1, &self.layout),
        );
    }
    fn ui(&mut self, ui: &mut Ui, _: &mut eframe::Frame) {
        let c = Theme::current(ui).colors;
        ResizablePanel::top("header")
            .exact_size(56.)
            .frame(
                Frame::new()
                    .fill(c.sidebar)
                    .inner_margin(egui::Margin::symmetric(18, 0)),
            )
            .show(ui, |ui| {
                ui.horizontal_centered(|ui| {
                    ui.add(
                        Lucide::Amphora
                            .size(25.)
                            .color(egui::Color32::from_rgb(223, 135, 83)),
                    );
                    ui.label(Type::H3.text(P::NAME));
                    if ui.available_width() > 450. {
                        ui.add(Lucide::ChevronRight.size(15.).color(c.muted));
                        ui.weak("Sample project");
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui
                            .add(
                                Button::new("Reset layout")
                                    .variant(Variant::Secondary)
                                    .size(Size::Small),
                            )
                            .clicked()
                        {
                            self.layout = P::layout();
                        }
                    });
                });
            });
        egui::CentralPanel::default()
            .frame(Frame::new().fill(c.background).inner_margin(6))
            .show(ui, |ui| {
                DockSpace::new("studio", &mut self.layout).show(
                    ui,
                    |name| name.clone().into(),
                    |ui, name| self.project.pane(ui, name),
                );
            });
    }
}
fn create<P: Project>(cc: &eframe::CreationContext<'_>) -> Box<dyn eframe::App> {
    egui_exekias::install(&cc.egui_ctx, Theme::dark());
    Box::new(Studio {
        project: P::default(),
        layout: cc
            .storage
            .and_then(|s| eframe::get_value::<SavedLayout>(s, P::NAME))
            .map_or_else(P::layout, |saved| saved.restore(P::NAME, 1, P::layout())),
    })
}
#[cfg(not(target_arch = "wasm32"))]
pub fn run<P: Project>() -> eframe::Result {
    eframe::run_native(
        P::NAME,
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default()
                .with_inner_size([1200., 780.])
                .with_min_inner_size([850., 580.]),
            ..Default::default()
        },
        Box::new(|cc| Ok(create::<P>(cc))),
    )
}
#[cfg(target_arch = "wasm32")]
#[path = "../../src/web.rs"]
mod web;
#[cfg(target_arch = "wasm32")]
pub fn run<P: Project>() -> eframe::Result {
    web::start(Box::new(|cc| Ok(create::<P>(cc))));
    Ok(())
}
