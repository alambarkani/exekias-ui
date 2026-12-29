//! Read-only file explorer with a bundled sample collection.
mod folder;
use egui::{Align, Frame, Layout, Ui};
use egui_exekias::{icons::Lucide, prelude::*};
use folder::Folder;
use std::path::PathBuf;

struct Explorer {
    folder: Folder,
    history: Vec<PathBuf>,
    error: Option<String>,
}
impl Explorer {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        egui_exekias::install(&cc.egui_ctx, Theme::dark());
        #[cfg(not(target_arch = "wasm32"))]
        let root = std::env::args_os().nth(1).map(PathBuf::from);
        #[cfg(target_arch = "wasm32")]
        let root: Option<PathBuf> = None;
        let (folder, error) = match Folder::load(root.is_some(), root.unwrap_or_default()) {
            Ok(folder) => (folder, None),
            Err(err) => (
                Folder::load(false, PathBuf::new()).unwrap(),
                Some(format!(
                    "Could not open folder. Showing sample files. {err}"
                )),
            ),
        };
        Self {
            folder,
            history: Vec::new(),
            error,
        }
    }
    fn navigate(&mut self, path: PathBuf, back: bool) {
        match Folder::load(self.folder.local, path) {
            Ok(folder) => {
                self.error = None;
                if back {
                    self.history.pop();
                } else {
                    self.history.push(self.folder.path.clone());
                }
                self.folder = folder;
            }
            Err(err) => self.error = Some(err.to_string()),
        }
    }
    fn details(&mut self, ui: &mut Ui) {
        ui.label(Type::H3.text("Details"));
        ui.add_space(12.);
        let grid = &self.folder.grid;
        let Some(index) = grid
            .selected_row()
            .filter(|i| grid.filter().is_empty() || grid.visible().contains(i))
        else {
            ui.weak("Select a row to inspect it.");
            return;
        };
        let row = grid.row(index).unwrap();
        let child = self.folder.child(index);
        let icon = if child.is_some() {
            Lucide::Folder
        } else {
            Lucide::FileText
        };
        ui.add(icon.size(50.).color(egui::Color32::from_rgb(223, 135, 83)));
        ui.add_space(6.);
        ui.label(Type::H3.text(&row[0]));
        ui.add(Separator);
        ui.add(DescriptionList::new(&[
            ("Kind", &row[1]),
            ("Bytes", &row[2]),
        ]));
        ui.add_space(12.);
        if let Some(path) = child
            && ui
                .add(Button::new("Open folder").icon(Lucide::ChevronRight))
                .clicked()
        {
            self.navigate(path.to_owned(), false);
        }
    }
    fn files(&mut self, ui: &mut Ui) {
        let result = DataGrid::new("files", &mut self.folder.grid)
            .multi_select(false)
            .height((ui.available_height() - 130.).max(168.))
            .show(ui);
        ui.add_space(6.);
        ui.weak(format!(
            "{} of {} items",
            result.matching_rows,
            self.folder.grid.len()
        ));
        if let Some(index) = result.activated_row
            && let Some(path) = self.folder.child(index)
        {
            self.navigate(path.to_owned(), false);
        }
    }
}
impl eframe::App for Explorer {
    fn ui(&mut self, ui: &mut Ui, _: &mut eframe::Frame) {
        let c = Theme::current(ui).colors;
        ResizablePanel::top("title")
            .exact_size(60.)
            .frame(
                Frame::new()
                    .fill(c.sidebar)
                    .inner_margin(egui::Margin::symmetric(24, 0)),
            )
            .show(ui, |ui| {
                ui.horizontal_centered(|ui| {
                    ui.add(
                        Lucide::Amphora
                            .size(27.)
                            .color(egui::Color32::from_rgb(223, 135, 83)),
                    );
                    ui.label(Type::H3.text("Hermes Archive"));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.add(Lucide::Lock.size(14.).color(c.muted));
                        ui.weak("Read only");
                    });
                });
            });
        egui::CentralPanel::default()
            .frame(Frame::new().fill(c.background).inner_margin(24))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    if ui
                        .add_enabled(
                            !self.history.is_empty(),
                            IconButton::new(Lucide::ChevronLeft, "Parent folder"),
                        )
                        .clicked()
                        && let Some(path) = self.history.last()
                    {
                        self.navigate(path.clone(), true);
                    }
                    let label = if self.folder.local {
                        self.folder.path.display().to_string()
                    } else if self.history.is_empty() {
                        "Sample collection".to_owned()
                    } else {
                        format!("Sample collection  /  {}", self.folder.path.display())
                    };
                    ui.add(egui::Label::new(Type::H3.text(label)).truncate());
                });
                if let Some(error) = &self.error {
                    ui.label(error);
                }
                ui.add_space(14.);
                let width = ui.available_width();
                if width >= 710. {
                    ui.horizontal_top(|ui| {
                        ui.allocate_ui_with_layout(
                            egui::vec2(width - 266., ui.available_height()),
                            Layout::top_down(Align::Min),
                            |ui| self.files(ui),
                        );
                        ui.add_space(10.);
                        ui.vertical(|ui| {
                            Card::new().show(ui, |ui| {
                                ui.set_width(200.);
                                self.details(ui);
                            });
                        });
                    });
                } else {
                    ScrollArea::vertical().show(ui, |ui| {
                        self.files(ui);
                        ui.add(Separator);
                        self.details(ui);
                    });
                }
            });
    }
}
#[cfg(not(target_arch = "wasm32"))]
fn main() -> eframe::Result {
    eframe::run_native(
        "Exekias File Explorer",
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default()
                .with_inner_size([960., 610.])
                .with_min_inner_size([410., 450.]),
            ..Default::default()
        },
        Box::new(|cc| Ok(Box::new(Explorer::new(cc)))),
    )
}
#[cfg(target_arch = "wasm32")]
#[path = "../../src/web.rs"]
mod web;
#[cfg(target_arch = "wasm32")]
fn main() {
    web::start(Box::new(|cc| Ok(Box::new(Explorer::new(cc)))))
}
