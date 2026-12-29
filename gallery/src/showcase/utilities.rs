use egui_exekias::prelude::*;
pub fn drag_drop(ui: &mut egui::Ui, checked: &mut bool) {
    let mut move_task = false;
    ui.columns(2, |columns| {
        for (index, column) in columns.iter_mut().enumerate() {
            let (_, dropped) = drop_zone::<u32, _>(column, |ui| {
                ui.set_width(ui.available_width());
                ui.set_min_height(116.);
                ui.strong(["To do", "Complete"][index]);
                if *checked == (index == 0) {
                    drag_source(ui, "task", 42_u32, |ui| {
                        ui.add(egui::Label::new("Review labels").selectable(false));
                    });
                    move_task |= ui.button("Move").clicked();
                } else {
                    ui.weak("Drop here");
                }
            });
            if dropped.is_some() && *checked != (index == 0) {
                move_task = true;
            }
        }
    });
    if move_task {
        *checked = !*checked;
    }
}
pub fn history(ui: &mut egui::Ui, history: &mut History<usize>) {
    ui.label(Type::H3.text(format!("Copies  /  {}", history.current())));
    ui.horizontal_wrapped(|ui| {
        if ui.add(Button::new("Add copy")).clicked() {
            history.edit(|n| *n += 1);
        }
        if ui
            .add_enabled(history.can_undo(), egui::Button::new("Undo"))
            .clicked()
        {
            history.undo();
        }
        if ui
            .add_enabled(history.can_redo(), egui::Button::new("Redo"))
            .clicked()
        {
            history.redo();
        }
    });
}
pub fn clipboard(ui: &mut egui::Ui, outcome: &mut String) {
    let field = ui.add(
        egui::TextEdit::singleline(outcome)
            .hint_text("Paste here")
            .desired_width(f32::INFINITY),
    );
    ui.horizontal_wrapped(|ui| {
        if ui.button("Copy sample").clicked() {
            Clipboard::copy(ui.ctx(), "Exekias UI");
        }
        if ui.button("Paste").clicked() {
            Clipboard::request_paste(&field);
        }
        if ui.button("Clear").clicked() {
            outcome.clear();
        }
    });
}
pub fn shortcut(ui: &mut egui::Ui, selected: &mut usize) {
    let shortcut = Shortcut::new(
        egui::Modifiers::COMMAND | egui::Modifiers::SHIFT,
        egui::Key::U,
    );
    let label = format!("Increment    {}", shortcut.label(ui.ctx()));
    if ui.add(Button::new(&label)).clicked() || shortcut.consume(ui) {
        *selected += 1;
    }
    ui.label(format!("Count  /  {selected}"));
}
pub fn selection(ui: &mut egui::Ui, selection: &mut Selection<usize>) {
    let keys = [7, 3, 9, 2];
    for (i, name) in ["Athens", "Corinth", "Delos", "Rhodes"].iter().enumerate() {
        if ui
            .selectable_label(selection.items().contains(&keys[i]), *name)
            .clicked()
        {
            let mode = SelectionMode::from_modifiers(ui.input(|i| i.modifiers));
            selection.select(&keys, i, mode);
        }
    }
    ui.weak(format!("{} selected", selection.items().len()));
}
pub fn saved_layout(ui: &mut egui::Ui, layout: &mut DockState<String>) {
    let id = ui.make_persistent_id("demo-layout");
    ui.horizontal_wrapped(|ui| {
        if ui.button("Save layout").clicked() {
            ui.ctx().data_mut(|data| {
                data.insert_persisted(id, SavedLayout::capture("demo", 1, layout));
            });
        }
        if ui.button("Restore").clicked()
            && let Some(saved) = ui
                .ctx()
                .data_mut(|data| data.get_persisted::<SavedLayout>(id))
        {
            *layout = saved.restore(
                "demo",
                1,
                DockState::new(vec!["Scene".into(), "Assets".into(), "Log".into()]),
            );
        }
    });
    DockSpace::new("saved", layout)
        .closeable(false)
        .floating(false)
        .show(
            ui,
            |name| name.clone().into(),
            |ui, name| {
                ui.heading(name);
            },
        );
}
pub fn breakpoints(ui: &mut egui::Ui, container_width: &mut f32) {
    let width = ui.available_width();
    ui.add(egui::Slider::new(container_width, 120.0..=width.max(120.)).text("Width"));
    ui.vertical(|ui| {
        ui.set_width(container_width.min(width));
        let class = Breakpoints::new(215., 365.).current(ui);
        ui.label(format!("{class:?}"));
        let count = match class {
            WidthClass::Compact => 1,
            WidthClass::Medium => 2,
            WidthClass::Wide => 3,
        };
        ui.columns(count, |columns| {
            for (i, col) in columns.iter_mut().enumerate() {
                col.group(|ui| {
                    ui.set_width(ui.available_width());
                    ui.label(format!("Pane {}", i + 1));
                });
            }
        });
    });
}
pub fn localization(ui: &mut egui::Ui, checked: &mut bool) {
    let mut messages = Messages::new("en");
    messages.add("en", [("count", "Objects on display: {n}")]);
    messages.add("el", [("count", "Εκθέματα: {n}")]);
    ui.horizontal(|ui| {
        ui.selectable_value(checked, true, "English");
        ui.selectable_value(checked, false, "Ελληνικά");
    });
    let language = messages.language(if *checked { "en" } else { "el-GR" });
    ui.label(Type::H3.text(language.format("count", &[("n", "42")])));
}
