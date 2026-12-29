use egui_exekias::prelude::*;
use egui_exekias_editor::*;
pub fn dock_space(ui: &mut egui::Ui, dock: &mut DockState<&'static str>) {
    DockSpace::new("preview", dock)
        .closeable(false)
        .floating(false)
        .show(
            ui,
            |name| (*name).into(),
            |ui, name| {
                ui.label(match *name {
                    "Scene" => "Camera  /  Key light  /  Amphora",
                    "Assets" => "Clay.material  /  Vessel.mesh",
                    _ => "Loaded 3 objects",
                });
            },
        );
}
pub fn inspector(ui: &mut egui::Ui, enabled: &mut bool, vector: &mut [f32; 3]) {
    Inspector::new("Object").show(ui, |ui| {
        ui.checkbox(enabled, "Active");
        ui.label("Position");
        ui.add(VectorEdit::new(vector));
    });
}
pub fn hierarchy(ui: &mut egui::Ui, target: &mut Option<usize>, filter: &mut String) {
    let children = [TreeNode::leaf(1, "Amphora"), TreeNode::leaf(2, "Plinth")];
    let roots = [
        TreeNode::branch(0, "Collection", &children),
        TreeNode::leaf(3, "Camera"),
    ];
    ui.add(Hierarchy {
        roots: &roots,
        selected: target,
        filter,
    });
}
pub fn asset_browser(ui: &mut egui::Ui, target: &mut Option<usize>, filter: &mut String) {
    use icons::Lucide;
    let assets = [
        ("Vessel", Lucide::Amphora),
        ("Plinth", Lucide::Box),
        ("Gallery", Lucide::Image),
        ("Script", Lucide::Code),
    ];
    ui.add(AssetBrowser {
        assets: &assets,
        selected: target,
        filter,
    });
}
pub fn log_viewer(ui: &mut egui::Ui, filter: &mut String, error_only: &mut bool) {
    let entries = [
        (Severity::Info, "Loading scene"),
        (Severity::Success, "Loaded 12 assets"),
        (Severity::Warning, "Fallback material"),
        (Severity::Error, "Missing sky texture"),
    ];
    ui.add(LogViewer {
        entries: &entries,
        filter,
        errors_only: error_only,
    });
}
pub fn console(ui: &mut egui::Ui, console: &mut Console) {
    if let Some(line) = console.show(ui) {
        match line.as_str() {
            "clear" => console.clear(),
            "help" => console.print("clear · help · or type a message"),
            _ => console.print(format!("Echo: {line}")),
        }
    }
}
pub fn code_editor(ui: &mut egui::Ui, source: &mut String) {
    ui.add(CodeEditor(source));
}
pub fn node_graph(ui: &mut egui::Ui, graph: &mut NodeGraph) {
    graph.show(ui, 204.);
    ui.weak(format!(
        "{} nodes  /  {} links",
        graph.nodes.len(),
        graph.links.len()
    ));
}
pub fn timeline_editor(ui: &mut egui::Ui, time: &mut f32, keys: &mut [f32; 4]) {
    ui.add(TimelineEditor { time, keys });
    ui.weak(format!("{:.2} seconds", *time * 10.));
}
pub fn curve_editor(ui: &mut egui::Ui, curve: &mut Curve) {
    ui.add(CurveEditor(curve));
}
pub fn gradient_editor(ui: &mut egui::Ui, gradient: &mut Gradient) {
    ui.add(GradientEditor(gradient));
}
pub fn vector_edit(ui: &mut egui::Ui, vector: &mut [f32; 3]) {
    ui.add(VectorEdit::new(vector).speed(0.1));
}
pub fn transform_edit(ui: &mut egui::Ui, transform: &mut Transform) {
    ui.add(TransformEdit(transform));
}
pub fn layer_list(ui: &mut egui::Ui, layers: &mut [Layer; 3], target: &mut Option<usize>) {
    ui.add(LayerList {
        layers,
        selected: target,
    });
}
pub fn minimap(ui: &mut egui::Ui, view: &mut egui::Rect) {
    use egui::pos2;
    let points = [
        pos2(0.15, 0.3),
        pos2(0.4, 0.55),
        pos2(0.57, 0.25),
        pos2(0.8, 0.66),
        pos2(0.68, 0.7),
    ];
    ui.add(Minimap {
        points: &points,
        viewport: view,
    });
}
