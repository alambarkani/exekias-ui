use super::Dashboard;
use egui::{Align, Layout, Ui};
use egui_exekias::{icons::Lucide, prelude::*};
impl Dashboard {
    pub(super) fn overview(&mut self, ui: &mut Ui) {
        ui.set_width(ui.available_width());
        ui.horizontal_wrapped(|ui| {
            ui.label(Type::Display.text("Iris launch"));
            ui.add(Badge::new(
                if self.project.completed() == self.project.tasks.len() {
                    "Up to date"
                } else {
                    "In progress"
                },
            ));
        });
        ui.weak("Design system release   /   Project overview");
        ui.add_space(16.);
        if ui.available_width() > 740. {
            Flex::new(&[1.8, 1.]).gap(20.).show(ui, |ui, index| {
                if index == 0 {
                    self.tasks(ui);
                } else {
                    self.summary(ui);
                }
            });
        } else {
            self.summary(ui);
            self.tasks(ui);
        }
    }
    fn summary(&mut self, ui: &mut Ui) {
        let total = self.project.tasks.len();
        let completed = self.project.completed();
        Card::new().padding(20).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(Type::H3.text("Release progress"));
            ui.add_space(10.);
            ui.horizontal(|ui| {
                ui.add(CircularProgress::new(completed as f32 / total.max(1) as f32).size(90.));
                ui.add_space(6.);
                ui.vertical(|ui| {
                    ui.label(Type::H2.text(format!("{completed} of {total}")));
                    ui.weak("Tasks completed");
                });
            });
            ui.add_space(10.);
            ui.add(Separator);
            ui.add(StatusIndicator::new(
                Severity::Success,
                &format!("{completed} complete"),
            ));
            ui.add(StatusIndicator::new(
                Severity::Info,
                &format!("{} remaining", total - completed),
            ));
            ui.add_space(4.);
            if ui
                .add_enabled(
                    completed > 0,
                    Button::new("Clear completed")
                        .variant(Variant::Outline)
                        .size(Size::Small),
                )
                .clicked()
            {
                self.clearing = true;
            }
        });
        ui.add_space(8.);
        ui.add(
            Alert::new(Severity::Info, "Demo workspace").detail("Changes stay in this session."),
        );
    }
    fn tasks(&mut self, ui: &mut Ui) {
        Card::new().padding(20).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(Type::H3.text("Tasks"));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui.add(Button::new("New task").icon(Lucide::Plus)).clicked() {
                        self.adding = true;
                    }
                });
            });
            ui.add_space(4.);
            ui.add(Tabs::new(&mut self.filter, &["All", "Open", "Completed"]));
            ui.add_space(4.);
            let mut visible = 0;
            for task in &mut self.project.tasks {
                if self.filter == 1 && task.done || self.filter == 2 && !task.done {
                    continue;
                }
                visible += 1;
                ui.add(Separator);
                ui.push_id(task.id, |ui| {
                    let max_chars = ((ui.available_width() - 48.) / 10.).max(8.) as usize;
                    let short = if task.title.chars().count() > max_chars {
                        format!(
                            "{}…",
                            task.title.chars().take(max_chars).collect::<String>()
                        )
                    } else {
                        task.title.clone()
                    };
                    if ui
                        .add(Checkbox::new(&mut task.done, &short))
                        .on_hover_text(&task.title)
                        .changed()
                    {
                        let message = if task.done {
                            "Task completed"
                        } else {
                            "Task reopened"
                        };
                        self.notifications
                            .push(ui, Toast::new(Severity::Success, message));
                    }
                });
            }
            if visible == 0 {
                ui.add(EmptyState::new(
                    "No matching tasks",
                    "Select another tab or add a task.",
                ));
            }
        });
    }
}
