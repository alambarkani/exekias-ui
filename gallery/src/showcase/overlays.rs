use egui_exekias::prelude::*;

pub fn dialog(ui: &mut egui::Ui, open: &mut bool) {
    if ui.primary_button("Open dialog").clicked() {
        *open = true;
    }
    Dialog::new("Workspace details").show(ui, open, |ui| {
        ui.label("Athena Studio · 12 members");
        if ui.primary_button("Done").clicked() {
            ui.close();
        }
    });
}

pub fn confirmation_dialog(ui: &mut egui::Ui, open: &mut bool, outcome: &mut String) {
    if ui
        .add(Button::new("Archive project").variant(Variant::Destructive))
        .clicked()
    {
        *open = true;
    }
    if let Some(accepted) =
        ConfirmationDialog::new("Archive project?", "The project will move to the archive.")
            .action("Archive")
            .destructive()
            .show(ui, open)
    {
        *outcome = if accepted {
            "Archived".into()
        } else {
            "Cancelled".into()
        };
    }
    ui.weak(outcome.as_str());
}

pub fn modal(ui: &mut egui::Ui, open: &mut bool) {
    if ui.primary_button("Show modal").clicked() {
        *open = true;
    }
    if *open {
        let modal = Modal::new(ui.make_persistent_id("modal")).show(ui.ctx(), |ui| {
            ui.label(Type::H3.text("Review complete"));
            if ui.primary_button("Continue").clicked() {
                ui.close();
            }
        });
        if modal.should_close() {
            *open = false;
        }
    }
}

pub fn drawer(ui: &mut egui::Ui, open: &mut bool, checked: &mut bool) {
    if ui.primary_button("Open filters").clicked() {
        *open = true;
    }
    Drawer::new("Filters").show(ui, open, |ui| {
        ui.add(Checkbox::new(checked, "Only show favorites"));
        if ui.primary_button("Apply").clicked() {
            ui.close();
        }
    });
}

pub fn sheet(ui: &mut egui::Ui, open: &mut bool, outcome: &mut String) {
    if ui.primary_button("Share project").clicked() {
        *open = true;
    }
    Sheet::new("Share with").show(ui, open, |ui| {
        for option in ["Team", "Workspace"] {
            if ui.button(option).clicked() {
                *outcome = option.into();
                ui.close();
            }
        }
    });
    ui.weak(outcome.as_str());
}

pub fn popover(ui: &mut egui::Ui, checked: &mut bool) {
    let anchor = ui.primary_button("View options");
    Popover::show(&anchor, |ui| {
        ui.add(Switch::new(checked).label("Show details"));
    });
}

pub fn tooltip(ui: &mut egui::Ui) {
    let target = ui.add(
        Button::new("Settings")
            .icon(icons::SETTINGS)
            .variant(Variant::Secondary),
    );
    Tooltip::for_enabled(&target).show(|ui| {
        ui.label("Manage workspace preferences");
    });
}

pub fn hover_card(ui: &mut egui::Ui) {
    let name = ui.link("Athena Studio");
    HoverCard::show(&name, |ui| {
        ui.label(Type::H3.text("Athena Studio"));
        ui.weak("Design team · 12 members");
        ui.add(StatusIndicator::new(Severity::Success, "Active"));
    });
}

pub fn floating_panel(ui: &mut egui::Ui, open: &mut bool, checked: &mut bool) {
    if ui.primary_button("Open inspector").clicked() {
        *open = true;
    }
    FloatingPanel::new("Inspector")
        .open(open)
        .default_width(240.)
        .show(ui.ctx(), |ui| {
            ui.add(Switch::new(checked).label("Snap to grid"));
        });
}
