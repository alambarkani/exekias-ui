use super::Example;
use egui::Ui;
use egui_exekias::prelude::*;
pub struct Preview {
    pub(super) history: History<usize>,
    pub(super) selection: Selection<usize>,
    pub(super) container_width: f32,
    pub(super) layout: DockState<String>,
    pub(super) editor: super::editor_state::EditorState,
    pub(super) interactive: bool,
    pub(super) grid_lines: bool,
    pub(super) bins: usize,
    pub(super) date: Date,
    pub(super) grid: GridModel,
    pub(super) cache: MarkdownCache,
    pub(super) zoom: f32,
    pub(super) limit: usize,
    pub(super) padding: i8,
    pub(super) gap: f32,
    pub(super) fraction: f32,
    pub(super) section: Option<usize>,
    pub(super) selected: usize,
    pub(super) outcome: String,
    pub(super) page: usize,
    pub(super) palette: CommandPalette,
    pub(super) node: Option<usize>,
    pub(super) severity: Severity,
    pub(super) notifications: NotificationCenter,
    pub(super) progress: f32,
    pub(super) busy: bool,
    pub(super) checked: bool,
    pub(super) open: bool,
}
impl Default for Preview {
    fn default() -> Self {
        Self {
            history: History::new(1, 16),
            selection: Selection::<usize>::default(),
            container_width: 360.0_f32,
            layout: DockState::new(vec![
                String::from("Scene"),
                String::from("Assets"),
                String::from("Log"),
            ]),
            editor: Default::default(),
            interactive: true,
            grid_lines: true,
            bins: 8,
            date: Date::new(2026, 6, 15).unwrap(),
            grid: GridModel::default(),
            cache: MarkdownCache::default(),
            zoom: 1.,
            limit: 3,
            padding: 12,
            gap: 8.,
            fraction: 0.45,
            section: Some(0),
            selected: 0,
            outcome: String::new(),
            page: 0,
            palette: CommandPalette::default().shortcut(egui::KeyboardShortcut::new(
                egui::Modifiers::COMMAND | egui::Modifiers::SHIFT,
                egui::Key::P,
            )),
            node: Some(2),
            severity: Severity::Success,
            notifications: NotificationCenter::default(),
            progress: 0.65,
            busy: true,
            checked: true,
            open: false,
        }
    }
}
impl Preview {
    pub fn inspector(&mut self, ui: &mut Ui, example: Example) {
        match example {
            item if item.utility() => {
                ui.weak(item.usage());
                if ui.button("Reset preview").clicked() {
                    *self = Self::default();
                }
            }
            item if item.editor() => {
                ui.weak(item.usage());
                if ui.button("Restore example").clicked() {
                    self.editor = Default::default();
                }
            }
            chart if chart.chart() => {
                ui.add(Switch::new(&mut self.interactive).label("Interactive"));
                if chart.chart_grid() {
                    ui.add(Switch::new(&mut self.grid_lines).label("Grid lines"));
                }
                if chart == Example::Histogram {
                    ui.label("Bins");
                    ui.add(egui::Slider::new(&mut self.bins, 2..=24));
                }
                ui.weak("Hover for values. Click a mark and use the arrow keys to explore.");
            }
            Example::DataGrid => {
                ui.add(Switch::new(&mut self.checked).label("Show filter"));
                if !self.checked {
                    self.grid.set_filter("");
                }
            }
            Example::AvatarGroup => {
                ui.label("Visible portraits");
                ui.add(egui::Slider::new(&mut self.limit, 1..=5));
            }
            Example::Chip | Example::Tag => {
                ui.add(
                    Switch::new(&mut self.checked).label(if example == Example::Chip {
                        "Selected"
                    } else {
                        "Visible"
                    }),
                );
            }
            Example::Calendar => {
                ui.label(format!("Selected {}", self.date));
            }
            Example::ImageViewer => {
                ui.label("Zoom");
                ui.add(egui::Slider::new(&mut self.zoom, 0.25..=4.));
            }
            Example::Stack
            | Example::Flex
            | Example::Grid
            | Example::Spacer
            | Example::Skeleton => {
                ui.label("Gap");
                ui.add(egui::Slider::new(&mut self.gap, 0. ..=18.));
            }
            Example::Container => {
                ui.label("Padding");
                ui.add(egui::Slider::new(&mut self.padding, 0..=20));
            }
            Example::Tabs | Example::Sidebar | Example::NavigationBar | Example::Stepper => {
                ui.label("Selected index");
                ui.add(egui::Slider::new(&mut self.selected, 0..=2));
            }
            Example::Pagination => {
                ui.label("Page index");
                ui.add(egui::Slider::new(&mut self.page, 0..=11));
            }
            Example::SplitView => {
                ui.label("Split fraction");
                ui.add(egui::Slider::new(&mut self.fraction, 0.1..=0.9));
            }
            Example::Alert
            | Example::Toast
            | Example::NotificationCenter
            | Example::Badge
            | Example::StatusIndicator => {
                ui.label("Severity");
                egui::ComboBox::from_id_salt("severity")
                    .width(ui.available_width())
                    .selected_text(format!("{:?}", self.severity))
                    .show_ui(ui, |ui| {
                        for level in [
                            Severity::Info,
                            Severity::Success,
                            Severity::Warning,
                            Severity::Error,
                        ] {
                            ui.selectable_value(&mut self.severity, level, format!("{level:?}"));
                        }
                    });
            }
            Example::Drawer | Example::Popover | Example::FloatingPanel => {
                ui.add(Switch::new(&mut self.checked).label("Checked"));
            }
            Example::ProgressBar | Example::CircularProgress => {
                ui.label("Progress");
                ui.add(egui::Slider::new(&mut self.progress, 0. ..=1.));
            }
            Example::LoadingOverlay => {
                ui.add(Switch::new(&mut self.busy).label("Loading"));
            }
            _ => {
                ui.weak(example.usage());
            }
        }
    }
    fn binding(&self, key: &str) -> String {
        match key {
            "history" => "let history = &mut History::new(1, 16);".into(),
            "selection" => "let selection = &mut Selection::<usize>::default();".into(),
            "container_width" => {
                format!("let container_width = &mut {:?}_f32;", self.container_width)
            }
            "layout" => concat!(
                "let layout = &mut DockState::new(vec![",
                "String::from(\"Scene\"), String::from(\"Assets\"), String::from(\"Log\")]);"
            )
            .into(),
            "bins" => format!("let bins = {};", self.bins),
            "interactive" => format!("let interactive = {};", self.interactive),
            "grid_lines" => format!("let grid_lines = {};", self.grid_lines),
            "grid" => "let grid = &mut GridModel::default();".into(),
            "cache" => "let cache = &mut MarkdownCache::default();".into(),
            "zoom" => format!("let zoom = &mut {:?};", self.zoom),
            "limit" => format!("let limit = &mut {};", self.limit),
            "date" => format!(
                "let date = &mut Date::new({}, {}, {}).unwrap();",
                self.date.year(),
                self.date.month(),
                self.date.day()
            ),
            "padding" => format!("let padding = {:?};", self.padding),
            "gap" => format!("let gap = {:?};", self.gap),
            "fraction" => format!("let fraction = &mut {:?};", self.fraction),
            "section" => format!("let section = &mut {:?};", self.section),
            "selected" => format!("let selected = &mut {:?};", self.selected),
            "outcome" => "let outcome = &mut String::new();".into(),
            "page" => format!("let page = &mut {:?};", self.page),
            "palette" => concat!(
                "let shortcut = egui::KeyboardShortcut::new(\n",
                "    egui::Modifiers::COMMAND | egui::Modifiers::SHIFT, egui::Key::P,\n",
                ");\nlet palette = &mut CommandPalette::default().shortcut(shortcut);"
            )
            .into(),
            "node" => format!("let node = &mut {:?};", self.node),
            "severity" => format!("let severity = Severity::{:?};", self.severity),
            "notifications" => "let notifications = &mut NotificationCenter::default();".into(),
            "progress" => format!("let progress = {:?};", self.progress),
            "busy" => format!("let busy = &mut {:?};", self.busy),
            "checked" => format!("let checked = &mut {:?};", self.checked),
            "open" => "let open = &mut false;".into(),
            _ => unreachable!("unknown preview binding"),
        }
    }
    pub fn code(&self, example: Example) -> String {
        let (source, name, bindings) = example.source();
        let mut code = String::from("use egui_exekias::prelude::*;\n\n");
        if example.editor() {
            if example == Example::DockSpace {
                code.insert_str(0, "// Enable the docking feature on egui_exekias.\n");
            } else {
                code.push_str("use egui_exekias_editor::*;\n\n");
            }
        }
        if example == Example::SavedLayout {
            code.insert_str(0, "// Enable docking, serde and egui persistence.\n");
        }
        if example.chart() {
            code.insert_str(0, "// Enable the charts feature on egui_exekias.\n");
        }
        if !bindings.is_empty() {
            if !example.chart()
                && !matches!(bindings, ["gap" | "padding" | "severity" | "progress"])
            {
                code.push_str("// Keep mutable values in app state.\n");
            }
            for key in bindings {
                let binding = if example.editor() {
                    super::editor_state::binding(key)
                } else {
                    self.binding(key)
                };
                code.push_str(&binding);
                code.push('\n');
            }
            code.push('\n');
        }
        let signature = format!("pub fn {name}(");
        let lines = source
            .lines()
            .skip_while(|line| !line.starts_with(&signature))
            .skip_while(|line| !line.ends_with('{'))
            .skip(1)
            .take_while(|line| *line != "}");
        for line in lines {
            code.push_str(line.strip_prefix("    ").unwrap_or(line));
            code.push('\n');
        }
        code
    }
}
