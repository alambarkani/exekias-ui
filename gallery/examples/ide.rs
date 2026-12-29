//! In-memory Rust workspace with a local command prompt.
mod studio;
use egui::Ui;
use egui_exekias::prelude::*;
use egui_exekias_editor::*;
use studio::{LayoutState, Project};

const FILES: [(&str, &str); 2] = [
    (
        "main.rs",
        r#"mod orbit;

fn main() {
    let distance = orbit::radius(3.0);
    println!("Orbit radius: {distance}");
}
"#,
    ),
    (
        "orbit.rs",
        r#"// Scene units
pub fn radius(scale: f32) -> f32 {
    12.0 * scale
}
"#,
    ),
];
struct Ide {
    buffers: [String; 2],
    active: Option<usize>,
    filter: String,
    console: Console,
    log_filter: String,
    errors: bool,
}
impl Default for Ide {
    fn default() -> Self {
        let mut console = Console::default();
        console.print("Local commands   •   help   stats   clear");
        Self {
            buffers: FILES.map(|(_, text)| text.to_owned()),
            active: Some(0),
            filter: String::new(),
            console,
            log_filter: String::new(),
            errors: false,
        }
    }
}
impl Project for Ide {
    const NAME: &'static str = "Athena IDE";
    fn layout() -> LayoutState {
        let mut layout = DockState::new(vec!["Project"]);
        let tree = layout.main_surface_mut();
        let [_, editor] = tree.split_right(DockNode::root(), 0.22, vec!["Source", "Outline"]);
        tree.split_below(editor, 0.68, vec!["Console", "Log"]);
        layout.map_tabs(|title| title.to_string())
    }
    fn pane(&mut self, ui: &mut Ui, pane: &str) {
        let index = self.active.filter(|&i| i < FILES.len()).unwrap_or(0);
        let (name, original) = FILES[index];
        let buffer = &mut self.buffers[index];
        match pane {
            "Project" => {
                let files = [TreeNode::leaf(0, "main.rs"), TreeNode::leaf(1, "orbit.rs")];
                let roots = [TreeNode::branch(2, "src", &files)];
                let mut selection = self.active;
                ui.add(Hierarchy {
                    roots: &roots,
                    selected: &mut selection,
                    filter: &mut self.filter,
                });
                if selection.is_some_and(|i| i < FILES.len()) {
                    self.active = selection;
                }
                ui.add(Separator);
                ui.weak("Changes stay in memory until exit.");
            }
            "Source" => {
                ui.horizontal(|ui| {
                    ui.strong(name);
                    if buffer != original {
                        ui.weak("Modified");
                    }
                    ui.weak(format!("{} lines", buffer.lines().count()));
                });
                ui.add(Separator);
                ui.push_id(index, |ui| ui.add(CodeEditor(buffer)));
            }
            "Outline" => {
                ui.strong(name);
                for (i, line) in buffer.lines().enumerate() {
                    if ["fn ", "pub fn ", "struct ", "enum ", "mod "]
                        .into_iter()
                        .any(|prefix| line.trim_start().starts_with(prefix))
                    {
                        ui.monospace(format!("{:>3}   {}", i + 1, line.trim()));
                    }
                }
            }
            "Console" => {
                if let Some(command) = self.console.show(ui) {
                    match command.as_str() {
                        "help" => self
                            .console
                            .print("stats  Show buffer size     clear  Clear output"),
                        "clear" => self.console.clear(),
                        "stats" => self.console.print(format!(
                            "{name}   {} bytes   {} lines",
                            buffer.len(),
                            buffer.lines().count()
                        )),
                        _ => self.console.print("Unknown command. Try help."),
                    }
                }
            }
            _ => {
                ui.add(LogViewer {
                    entries: &[
                        (Severity::Info, "Workspace initialized"),
                        (Severity::Success, "Two source buffers loaded"),
                    ],
                    filter: &mut self.log_filter,
                    errors_only: &mut self.errors,
                });
            }
        }
    }
}
fn main() -> eframe::Result {
    studio::run::<Ide>()
}
