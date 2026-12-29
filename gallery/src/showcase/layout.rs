use egui_exekias::prelude::*;

pub fn container(ui: &mut egui::Ui, padding: i8) {
    Container::new()
        .padding(padding)
        .max_width(260.)
        .show(ui, |ui| {
            ui.label(Type::H3.text("Project files"));
            ui.weak("24 items in this workspace");
        });
}

pub fn stack(ui: &mut egui::Ui, gap: f32) {
    Stack::vertical().gap(gap).show(ui, |ui| {
        ui.label(Type::H3.text("Team workspace"));
        ui.label("Athena Studio");
        ui.weak("Updated today");
    });
}

pub fn flex(ui: &mut egui::Ui, gap: f32) {
    Flex::new(&[1., 2.]).gap(gap).show(ui, |ui, index| {
        Card::new().padding(10).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(["Files", "Document preview"][index]);
        });
    });
}

pub fn grid(ui: &mut egui::Ui, gap: f32) {
    Grid::new("project").spacing([20., gap]).show(ui, |ui| {
        for (key, value) in [
            ("Workspace", "Athena"),
            ("Plan", "Studio"),
            ("Members", "12"),
        ] {
            ui.weak(key);
            ui.label(value);
            ui.end_row();
        }
    });
}

pub fn spacer(ui: &mut egui::Ui, gap: f32) {
    ui.horizontal(|ui| {
        ui.label("Before");
        ui.add(Spacer(gap));
        ui.label("After");
    });
}

pub fn scroll_area(ui: &mut egui::Ui) {
    ScrollArea::vertical()
        .max_height(130.)
        .show_rows(ui, 22., 100, |ui, rows| {
            for row in rows {
                ui.label(format!("Recording {:03}", row + 1));
            }
        });
}

pub fn resizable_panel(ui: &mut egui::Ui) {
    ResizablePanel::left("files")
        .resizable(true)
        .default_size(110.)
        .size_range(80. ..=190.)
        .show(ui, |ui| {
            ui.label("Explorer");
            ui.weak("Assets");
            ui.weak("Scenes");
        });
    egui::CentralPanel::default().show(ui, |ui| {
        ui.label("Editor");
    });
}

pub fn split_view(ui: &mut egui::Ui, fraction: &mut f32) {
    SplitView::new(fraction).height(130.).show(
        ui,
        |ui| {
            ui.label(Type::H3.text("Files"));
            ui.weak("Notes");
            ui.weak("Sketches");
        },
        |ui| {
            ui.label(Type::H3.text("Preview"));
            ui.weak("Choose a document");
        },
    );
}

pub fn collapsible(ui: &mut egui::Ui) {
    Collapsible::new("Advanced settings")
        .id_salt("advanced")
        .default_open(true)
        .show(ui, |ui| {
            ui.label("Backup interval");
            ui.weak("Every 15 minutes");
        });
}

pub fn accordion(ui: &mut egui::Ui, section: &mut Option<usize>) {
    Accordion::new(section, &["General", "Sharing", "Security"]).show(ui, |ui, index| {
        ui.weak(
            [
                "Workspace preferences",
                "Invite collaborators",
                "Manage sign-in",
            ][index],
        );
    });
}

pub fn aspect_ratio(ui: &mut egui::Ui) {
    Container::new().max_width(268.).show(ui, |ui| {
        AspectRatio::new(16. / 9.).show(ui, |ui| {
            let rect = ui.max_rect();
            let colors = Theme::current(ui).colors;
            ui.painter().rect_filled(rect, 8, colors.elevated);
            ui.centered_and_justified(|ui| ui.label(Type::H3.text("16 : 9")));
        });
    });
}
