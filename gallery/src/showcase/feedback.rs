use egui_exekias::prelude::*;

pub fn alert(ui: &mut egui::Ui, severity: Severity) {
    let (title, detail) = match severity {
        Severity::Info => ("Update available", "Restart to install the new version."),
        Severity::Success => ("Changes saved", "Your workspace is up to date."),
        Severity::Warning => ("Storage nearly full", "Archive unused project files."),
        Severity::Error => ("Upload failed", "Check the connection and retry."),
    };
    ui.add(Alert::new(severity, title).detail(detail));
}

pub fn toast(ui: &mut egui::Ui, notifications: &mut NotificationCenter, severity: Severity) {
    if ui.primary_button("Show notification").clicked() {
        notifications.push(ui, Toast::new(severity, "Workspace activity").duration(4.));
    }
    notifications.show_toasts(ui, "activity");
}

pub fn notification_center(
    ui: &mut egui::Ui,
    notifications: &mut NotificationCenter,
    severity: Severity,
) {
    if ui.primary_button("Add message").clicked() {
        notifications.push(
            ui,
            Toast::new(severity, format!("Activity {}", notifications.len() + 1)),
        );
    }
    notifications.show(ui);
}

pub fn progress_bar(ui: &mut egui::Ui, progress: f32) {
    ui.add(ProgressBar::new(progress).show_percentage());
}

pub fn circular_progress(ui: &mut egui::Ui, progress: f32) {
    ui.vertical_centered(|ui| {
        ui.add(CircularProgress::new(progress));
    });
}

pub fn spinner(ui: &mut egui::Ui) {
    ui.horizontal(|ui| {
        ui.add(Spinner);
        ui.label("Syncing workspace");
    });
}

pub fn skeleton(ui: &mut egui::Ui, gap: f32) {
    Stack::vertical().gap(gap).show(ui, |ui| {
        ui.add(Skeleton::new(146., 18.));
        ui.add(Skeleton::new(264., 12.));
        ui.add(Skeleton::new(222., 12.));
    });
}

pub fn loading_overlay(ui: &mut egui::Ui, busy: &mut bool) {
    ui.add(Switch::new(busy).label("Saving"));
    LoadingOverlay(*busy).show(ui, |ui| {
        Card::new().padding(10).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label("Preferences");
                ui.primary_button("Apply");
            });
        });
    });
}

pub fn empty_state(ui: &mut egui::Ui, outcome: &mut String) {
    EmptyState::new("No projects", "Create a project to get started.").show(ui, |ui| {
        if ui.primary_button("New project").clicked() {
            *outcome = "Project created".into();
        }
        ui.weak(outcome.as_str());
    });
}

pub fn error_state(ui: &mut egui::Ui, outcome: &mut String) {
    ErrorState::new("Connection lost", "Unable to refresh your projects.").show(ui, |ui| {
        if ui.primary_button("Retry").clicked() {
            *outcome = "Retry requested".into();
        }
        ui.weak(outcome.as_str());
    });
}

pub fn badge(ui: &mut egui::Ui, severity: Severity) {
    ui.add(Badge::new(&format!("{severity:?}")).severity(severity));
}

pub fn status_indicator(ui: &mut egui::Ui, severity: Severity) {
    let label = match severity {
        Severity::Info => "Connecting",
        Severity::Success => "Online",
        Severity::Warning => "Degraded",
        Severity::Error => "Offline",
    };
    ui.add(StatusIndicator::new(severity, label));
}
