//! A local project dashboard using the Exekias application controls.
mod project;
mod views;
use egui::{Align, Frame, Key, KeyboardShortcut, Layout, Modifiers, Ui};
use egui_exekias::{icons::Lucide, prelude::*};
use project::Project;

struct Dashboard {
    project: Project,
    filter: usize,
    draft: String,
    adding: bool,
    clearing: bool,
    history: bool,
    notifications: NotificationCenter,
    palette: CommandPalette,
}
impl Dashboard {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        egui_exekias::install(&cc.egui_ctx, Theme::dark());
        Self {
            project: Project::sample(),
            filter: 0,
            draft: String::new(),
            adding: false,
            clearing: false,
            history: false,
            notifications: NotificationCenter::default(),
            palette: CommandPalette::default()
                .shortcut(KeyboardShortcut::new(Modifiers::COMMAND, Key::K)),
        }
    }
    fn header(&mut self, ui: &mut Ui) {
        let c = Theme::current(ui).colors;
        ui.horizontal_centered(|ui| {
            ui.add(
                Lucide::Amphora
                    .size(27.)
                    .color(egui::Color32::from_rgb(223, 135, 83)),
            );
            ui.label(Type::H3.text("Athena Studio"));
            if ui.available_width() > 420. {
                ui.add(Lucide::ChevronRight.size(15.).color(c.muted));
                ui.weak("Projects");
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui
                    .add(IconButton::new(Lucide::Bell, "Notifications"))
                    .clicked()
                {
                    self.history = true;
                }
                if ui
                    .add(
                        Button::new("Commands")
                            .variant(Variant::Secondary)
                            .size(Size::Small)
                            .icon(Lucide::Command),
                    )
                    .on_hover_text("Ctrl / Cmd + K")
                    .clicked()
                {
                    self.palette.open();
                }
            });
        });
    }
    fn overlays(&mut self, ui: &mut Ui) {
        if let Some(index) = self.palette.show(
            ui,
            &[
                "New task",
                "Show all tasks",
                "Show open tasks",
                "Show completed tasks",
                "Notifications",
            ],
        ) {
            match index {
                0 => self.adding = true,
                1..=3 => self.filter = index - 1,
                _ => self.history = true,
            }
        }
        let add = Dialog::new("New task").show(ui, &mut self.adding, |ui| {
            ui.add(TextInput::new(&mut self.draft, "Task name").hint("What needs to happen?"));
            let create = ui
                .add_enabled(!self.draft.trim().is_empty(), Button::new("Create task"))
                .clicked();
            if create {
                ui.close();
            }
            create
        });
        if add == Some(true) {
            self.project.add(self.draft.trim().into());
            self.notifications
                .push(ui, Toast::new(Severity::Success, "Task created"));
            self.filter = 0;
        }
        if !self.adding {
            self.draft.clear();
        }
        if ConfirmationDialog::new(
            "Remove completed tasks?",
            "Only completed tasks will be removed from this demo.",
        )
        .action("Remove")
        .destructive()
        .show(ui, &mut self.clearing)
            == Some(true)
        {
            self.project.remove_completed();
            self.filter = 0;
            self.notifications
                .push(ui, Toast::new(Severity::Info, "Completed tasks removed"));
        }
        Drawer::new("Notifications").show(ui, &mut self.history, |ui| self.notifications.show(ui));
        self.notifications.show_toasts(ui, "project-updates");
    }
}
impl eframe::App for Dashboard {
    fn ui(&mut self, ui: &mut Ui, _: &mut eframe::Frame) {
        let c = Theme::current(ui).colors;
        ResizablePanel::top("header")
            .exact_size(62.)
            .frame(
                Frame::new()
                    .fill(c.sidebar)
                    .inner_margin(egui::Margin::symmetric(24, 0)),
            )
            .show(ui, |ui| self.header(ui));
        egui::CentralPanel::default()
            .frame(Frame::new().fill(c.background).inner_margin(26))
            .show(ui, |ui| {
                ScrollArea::vertical().show(ui, |ui| self.overview(ui));
            });
        self.overlays(ui);
    }
}
#[cfg(not(target_arch = "wasm32"))]
fn main() -> eframe::Result {
    eframe::run_native(
        "Exekias Dashboard",
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default()
                .with_inner_size([1060., 740.])
                .with_min_inner_size([410., 500.]),
            ..Default::default()
        },
        Box::new(|cc| Ok(Box::new(Dashboard::new(cc)))),
    )
}
#[cfg(target_arch = "wasm32")]
#[path = "../../src/web.rs"]
mod web;
#[cfg(target_arch = "wasm32")]
fn main() {
    web::start(Box::new(|cc| Ok(Box::new(Dashboard::new(cc)))))
}
