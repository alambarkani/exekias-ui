use egui_exekias::prelude::*;

pub fn tabs(ui: &mut egui::Ui, selected: &mut usize) {
    ui.add(Tabs::new(selected, &["Overview", "Activity", "Members"]));
    ui.add_space(6.);
    ui.weak(["Project summary", "Recent changes", "Team directory"][*selected]);
}

pub fn sidebar(ui: &mut egui::Ui, selected: &mut usize) {
    ui.add(Sidebar::new(
        selected,
        &["Workspace", "Projects", "Settings"],
    ));
}

pub fn navigation_bar(ui: &mut egui::Ui, selected: &mut usize) {
    ui.add(NavigationBar::new(
        selected,
        &["Home", "Library", "Account"],
    ));
}

pub fn breadcrumbs(ui: &mut egui::Ui, outcome: &mut String) {
    let path = ["Studio", "Projects", "Athena"];
    if let Some(index) = Breadcrumbs::new(&path).show(ui) {
        *outcome = format!("Go to {}", path[index]);
    }
    ui.weak(outcome.as_str());
}

pub fn pagination(ui: &mut egui::Ui, page: &mut usize) {
    ui.add(Pagination::new(page, 12));
}

pub fn menu_bar(ui: &mut egui::Ui, outcome: &mut String) {
    MenuBar::new().ui(ui, |ui| {
        for (group, actions) in [("File", ["Open", "Save"]), ("Edit", ["Undo", "Redo"])] {
            ui.menu_button(group, |ui| {
                for action in actions {
                    if ui.button(action).clicked() {
                        *outcome = action.into();
                        ui.close();
                    }
                }
            });
        }
    });
    ui.weak(outcome.as_str());
}

pub fn dropdown_menu(ui: &mut egui::Ui, outcome: &mut String) {
    DropdownMenu::new("Export as").ui(ui, |ui| {
        for format in ["PNG", "SVG", "PDF"] {
            if ui.button(format).clicked() {
                *outcome = format!("Selected {format}");
                ui.close();
            }
        }
    });
    ui.weak(outcome.as_str());
}

pub fn context_menu(ui: &mut egui::Ui, outcome: &mut String) {
    let target = ui.add(Button::new("Right-click this file").variant(Variant::Secondary));
    ContextMenu::show(&target, |ui| {
        for action in ["Rename", "Duplicate"] {
            if ui.button(action).clicked() {
                *outcome = action.into();
                ui.close();
            }
        }
    });
    ui.weak(outcome.as_str());
}

pub fn command_palette(ui: &mut egui::Ui, palette: &mut CommandPalette, outcome: &mut String) {
    if ui.primary_button("Open commands").clicked() {
        palette.open();
    }
    let commands = [
        "Create project",
        "Open settings",
        "Show keyboard shortcuts",
        "Switch workspace",
    ];
    if let Some(index) = palette.show(ui, &commands) {
        *outcome = commands[index].into();
    }
    ui.weak(outcome.as_str());
}

pub fn stepper(ui: &mut egui::Ui, selected: &mut usize) {
    ui.add(Stepper::new(selected, &["Details", "Review", "Finish"]));
}

pub fn tree_view(ui: &mut egui::Ui, node: &mut Option<usize>) {
    let files = [
        TreeNode::leaf(2, "Sketches"),
        TreeNode::leaf(3, "References"),
    ];
    let roots = [
        TreeNode::branch(1, "Assets", &files),
        TreeNode::leaf(4, "Readme"),
    ];
    ui.add(TreeView::new(node, &roots));
}

pub fn toolbar(ui: &mut egui::Ui, outcome: &mut String) {
    Toolbar::show(ui, |ui| {
        for (icon, name) in [
            (icons::Lucide::Plus, "New"),
            (icons::SAVE, "Save"),
            (icons::SETTINGS, "Settings"),
        ] {
            if ui.add(IconButton::new(icon, name)).clicked() {
                *outcome = name.into();
            }
        }
    });
    ui.weak(outcome.as_str());
}
