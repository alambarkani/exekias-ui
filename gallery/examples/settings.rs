//! A small native settings editor with a validated draft and explicit save.
use egui_exekias::{icons::Lucide, prelude::*};
use serde::{Deserialize, Serialize};

#[derive(Clone, PartialEq, Serialize, Deserialize)]
struct Preferences {
    workspace: String,
    delivery: usize,
    channels: [bool; 3],
    reminder: [u8; 2],
    volume: u8,
    alerts: bool,
}
impl Default for Preferences {
    fn default() -> Self {
        Self {
            workspace: "Athena".into(),
            delivery: 1,
            channels: [true, true, false],
            reminder: [9, 30],
            volume: 60,
            alerts: true,
        }
    }
}

struct Settings {
    saved: Preferences,
    draft: Preferences,
}

impl Settings {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        egui_exekias::install(&cc.egui_ctx, Theme::new(Scheme::Midnight));
        let saved: Preferences = cc
            .storage
            .and_then(|s| eframe::get_value(s, "preferences"))
            .unwrap_or_default();
        Self {
            draft: saved.clone(),
            saved,
        }
    }
    fn preferences(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        ui.label(Type::Display.text("Workspace settings"));
        ui.weak("Choose how this workspace sends you updates.");
        ui.add_space(12.);
        let mut validation = Validation::default();
        validation
            .required("workspace", &self.draft.workspace)
            .check(
                "workspace",
                self.draft.workspace.trim().chars().count() >= 3,
                "Use at least three characters",
            );
        let edited = Card::new()
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                let field = ui.add(
                    Field::new(TextInput::new(&mut self.draft.workspace, "Workspace name"))
                        .error(validation.error("workspace")),
                );
                ui.add(Separator);
                ui.add(Switch::new(&mut self.draft.alerts).label("Enable notifications"));
                ui.add_enabled_ui(self.draft.alerts, |ui| {
                    ui.add(MultiSelect::new(
                        &mut self.draft.channels,
                        "Channels",
                        &["Desktop", "Email", "Mobile"],
                    ));
                    ui.add(Select::new(
                        &mut self.draft.delivery,
                        "Frequency",
                        &["Instant", "Daily", "Weekly"],
                    ));
                    if self.draft.delivery != 0 {
                        ui.add(TimePicker::new(&mut self.draft.reminder, "Delivery time"));
                    }
                    ui.add(Slider::new(&mut self.draft.volume, 0..=100).label("Alert volume"));
                });
                field.changed()
            })
            .inner;
        let dirty = self.saved != self.draft;
        ui.add_space(8.);
        ui.horizontal_wrapped(|ui| {
            if ui
                .add_enabled(
                    dirty && validation.is_valid() && !edited,
                    Button::new("Save changes").icon(Lucide::Save),
                )
                .clicked()
            {
                self.saved = self.draft.clone();
                if let Some(storage) = frame.storage_mut() {
                    eframe::set_value(storage, "preferences", &self.saved);
                    storage.flush();
                }
            }
            if ui
                .add_enabled(dirty, Button::new("Discard").variant(Variant::Secondary))
                .clicked()
            {
                self.draft = self.saved.clone();
            }
        });
        ui.weak(if self.saved == self.draft {
            "No pending changes"
        } else {
            "Unsaved changes"
        });
    }
}
impl eframe::App for Settings {
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .inner_margin(24)
                    .fill(Theme::current(ui).colors.background),
            )
            .show(ui, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| self.preferences(ui, frame));
            });
    }
}
#[cfg(not(target_arch = "wasm32"))]
fn main() -> eframe::Result {
    eframe::run_native(
        "Exekias Settings",
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default().with_inner_size([500., 620.]),
            ..Default::default()
        },
        Box::new(|cc| Ok(Box::new(Settings::new(cc)))),
    )
}

#[cfg(target_arch = "wasm32")]
#[path = "../src/web.rs"]
mod web;
#[cfg(target_arch = "wasm32")]
fn main() {
    web::start(Box::new(|cc| Ok(Box::new(Settings::new(cc)))))
}
