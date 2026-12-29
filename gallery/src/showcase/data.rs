use egui_exekias::prelude::*;
pub fn table(ui: &mut egui::Ui) {
    Table::new(ui)
        .striped(true)
        .column(TableColumn::remainder())
        .column(TableColumn::exact(85.))
        .header(26., |mut row| {
            for label in ["Collection", "Objects"] {
                row.col(|ui| {
                    ui.strong(label);
                });
            }
        })
        .body(|mut body| {
            for pair in [["Attica", "418"], ["Corinth", "236"], ["Rhodes", "107"]] {
                body.row(26., |mut row| {
                    for value in pair {
                        row.col(|ui| {
                            ui.label(value);
                        });
                    }
                });
            }
        });
}
pub fn data_grid(ui: &mut egui::Ui, grid: &mut GridModel, checked: &mut bool) {
    if grid.headers().is_empty() {
        *grid = GridModel::new(
            ["Record", "Collection", "Objects"],
            (0..1000).map(|i| {
                [
                    format!("AC-{i:04}"),
                    ["Attica", "Corinth", "Rhodes"][i % 3].to_owned(),
                    (i * 37 % 211).to_string(),
                ]
            }),
        )
        .numeric_column(2);
    }
    let result = DataGrid::new("records", grid)
        .filterable(*checked)
        .height(208.)
        .show(ui);
    ui.weak(format!(
        "{} records  /  {} selected",
        result.matching_rows,
        grid.selected().len()
    ));
}
pub fn virtual_list(ui: &mut egui::Ui) {
    VirtualList::new(100_000, 24.)
        .height(160.)
        .show(ui, |ui, index| {
            ui.label(format!("Archive record  {:06}", index + 1));
        });
}
pub fn list(ui: &mut egui::Ui, node: &mut Option<usize>) {
    ui.add(List::new(node, &["Attica", "Corinth", "Rhodes", "Sparta"]));
}
pub fn avatar(ui: &mut egui::Ui) {
    ui.add(Avatar::new("Iris Nikolaou").size(56.));
}
pub fn avatar_group(ui: &mut egui::Ui, limit: &mut usize) {
    ui.add(
        AvatarGroup::new(&[
            "Iris Nikolaou",
            "Alex Petros",
            "Thea Olive",
            "Nikos Aster",
            "Melina Costa",
        ])
        .limit(*limit),
    );
}
pub fn chip(ui: &mut egui::Ui, checked: &mut bool) {
    ui.add(Chip::new(checked, "On display"));
}
pub fn tag(ui: &mut egui::Ui, checked: &mut bool) {
    if *checked {
        if ui.add(Tag::new("Black figure").removable()).clicked() {
            *checked = false;
        }
    } else if ui.add(Button::new("Restore tag")).clicked() {
        *checked = true;
    }
}
pub fn timeline(ui: &mut egui::Ui) {
    ui.add(Timeline::new(&[
        ("09:10", "Record created"),
        ("10:25", "Photographs attached"),
        ("14:00", "Review completed"),
    ]));
}
pub fn calendar(ui: &mut egui::Ui, date: &mut Date) {
    ui.add(Calendar::new(date));
}
pub fn description_list(ui: &mut egui::Ui) {
    ui.add(DescriptionList::new(&[
        ("Object", "Amphora"),
        ("Origin", "Attica"),
        ("Material", "Terracotta"),
    ]));
}
pub fn code_block(ui: &mut egui::Ui) {
    ui.add(CodeBlock::rust(
        "fn main() {\n    println!(\"Hello, Athens!\");\n}",
    ));
}
pub fn markdown_viewer(ui: &mut egui::Ui, cache: &mut MarkdownCache) {
    ui.add(MarkdownViewer::new(cache,"## Conservation notes\n\n**Attic amphora** · circa 530 BCE\n\n- Rim intact\n- Minor wear on the base"));
}
pub fn image_viewer(ui: &mut egui::Ui, zoom: &mut f32) {
    let image = icons::Lucide::Amphora
        .size(180.)
        .color(egui::Color32::from_rgb(220, 133, 82))
        .image()
        .alt_text("Amphora");
    ui.add(ImageViewer::new(image, zoom).height(150.));
}
pub fn statistic_card(ui: &mut egui::Ui) {
    ui.add(
        StatisticCard::new("Catalogued objects", "12,486")
            .change(8.4)
            .detail("Since last month"),
    );
}
