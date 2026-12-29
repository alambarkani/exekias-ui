use egui_exekias::prelude::*;
use egui_exekias_editor::*;

// Use the same initializers for the live tools and their copyable snippets.
macro_rules! editor_state {
    ($($field:ident: $ty:ty = $value:expr),* $(,)?) => {
        pub(super) struct EditorState {
            $(pub(super) $field: $ty,)*
        }

        impl Default for EditorState {
            fn default() -> Self {
                Self { $($field: $value,)* }
            }
        }

        pub fn binding(key: &str) -> String {
            let value = match key {
                $(stringify!($field) => stringify!($value),)*
                _ => unreachable!("unknown editor binding"),
            };
            format!("let {key} = &mut {value};")
        }
    }
}

editor_state! {
    dock: DockState<&'static str> = DockState::new(vec!["Scene", "Assets", "Logs"]),
    filter: String = String::new(),
    source: String = String::from("fn main() {\n    let title = \"Athena\";\n    println!(\"{title}\");\n}"),
    target: Option<usize> = Some(1),
    error_only: bool = false,
    console: Console = Console::default(),
    graph: NodeGraph = {
        let mut graph = NodeGraph::new(vec![
            GraphNode::new("Input", 0., 0.25),
            GraphNode::new("Mix", 0.5, 0.65),
            GraphNode::new("Output", 1., 0.2),
        ]);
        graph.toggle_link(0, 1);
        graph.toggle_link(1, 2);
        graph
    },
    time: f32 = 0.42_f32,
    keys: [f32; 4] = [0.1, 0.35, 0.65, 0.9],
    curve: Curve = Curve::default(),
    gradient: Gradient = Gradient::new(
        egui::Color32::from_rgb(101, 78, 219),
        egui::Color32::from_rgb(255, 159, 93),
    ),
    vector: [f32; 3] = [1., 2., 3.],
    transform: Transform = Transform::default(),
    layers: [Layer; 3] = [
        Layer::new(1, "Highlights"),
        Layer::new(2, "Geometry"),
        Layer::new(3, "Ground"),
    ],
    view: egui::Rect = egui::Rect::from_min_max(egui::pos2(0.12, 0.2), egui::pos2(0.52, 0.7)),
    enabled: bool = true,
}
