use crate::controls::{Control, Demo};
use crate::showcase::{Example, Preview};
use egui::Ui;
use egui_exekias::{icons::Lucide, prelude::*};
use serde::{Deserialize, Serialize};

#[derive(Default, Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Page {
    #[default]
    Button,
    IconButton,
    Checkbox,
    Switch,
    TextInput,
    Control(Control),
    Showcase(Example),
    Card,
    Separator,
    Colors,
    Spacing,
    Elevation,
    States,
    Diagnostics,
    Typography,
    Icons,
    Motion,
}
impl Page {
    pub const GROUPS: &'static [(&'static str, &'static [Page])] = &[
        (
            "ACTIONS",
            &[
                Self::Button,
                Self::IconButton,
                Self::Control(Control::ToggleButton),
                Self::Control(Control::ButtonGroup),
                Self::Control(Control::SplitButton),
                Self::Control(Control::FloatingActionButton),
                Self::Control(Control::Link),
                Self::Control(Control::CopyButton),
            ],
        ),
        (
            "FORMS",
            &[
                Self::Checkbox,
                Self::Switch,
                Self::TextInput,
                Self::Control(Control::TextArea),
                Self::Control(Control::PasswordInput),
                Self::Control(Control::NumberInput),
                Self::Control(Control::SearchInput),
                Self::Control(Control::RadioGroup),
                Self::Control(Control::Slider),
                Self::Control(Control::RangeSlider),
                Self::Control(Control::Select),
                Self::Control(Control::MultiSelect),
                Self::Control(Control::ComboBox),
                Self::Control(Control::ColorPicker),
                Self::Control(Control::DatePicker),
                Self::Control(Control::TimePicker),
                Self::Control(Control::FilePicker),
                Self::Control(Control::TagInput),
                Self::Control(Control::OtpInput),
                Self::Control(Control::Validation),
            ],
        ),
        (
            "LAYOUT",
            &[
                Self::Card,
                Self::Separator,
                Self::Showcase(Example::Container),
                Self::Showcase(Example::Stack),
                Self::Showcase(Example::Flex),
                Self::Showcase(Example::Grid),
                Self::Showcase(Example::Spacer),
                Self::Showcase(Example::ScrollArea),
                Self::Showcase(Example::ResizablePanel),
                Self::Showcase(Example::SplitView),
                Self::Showcase(Example::Collapsible),
                Self::Showcase(Example::Accordion),
                Self::Showcase(Example::AspectRatio),
            ],
        ),
        (
            "NAVIGATION",
            &[
                Self::Showcase(Example::Tabs),
                Self::Showcase(Example::Sidebar),
                Self::Showcase(Example::NavigationBar),
                Self::Showcase(Example::Breadcrumbs),
                Self::Showcase(Example::Pagination),
                Self::Showcase(Example::MenuBar),
                Self::Showcase(Example::DropdownMenu),
                Self::Showcase(Example::ContextMenu),
                Self::Showcase(Example::CommandPalette),
                Self::Showcase(Example::Stepper),
                Self::Showcase(Example::TreeView),
                Self::Showcase(Example::Toolbar),
            ],
        ),
        (
            "FEEDBACK",
            &[
                Self::Showcase(Example::Alert),
                Self::Showcase(Example::Toast),
                Self::Showcase(Example::NotificationCenter),
                Self::Showcase(Example::ProgressBar),
                Self::Showcase(Example::CircularProgress),
                Self::Showcase(Example::Spinner),
                Self::Showcase(Example::Skeleton),
                Self::Showcase(Example::LoadingOverlay),
                Self::Showcase(Example::EmptyState),
                Self::Showcase(Example::ErrorState),
                Self::Showcase(Example::Badge),
                Self::Showcase(Example::StatusIndicator),
            ],
        ),
        (
            "OVERLAYS",
            &[
                Self::Showcase(Example::Dialog),
                Self::Showcase(Example::ConfirmationDialog),
                Self::Showcase(Example::Modal),
                Self::Showcase(Example::Drawer),
                Self::Showcase(Example::Sheet),
                Self::Showcase(Example::Popover),
                Self::Showcase(Example::Tooltip),
                Self::Showcase(Example::HoverCard),
                Self::Showcase(Example::FloatingPanel),
            ],
        ),
        (
            "DATA DISPLAY",
            &[
                Self::Showcase(Example::Table),
                Self::Showcase(Example::DataGrid),
                Self::Showcase(Example::VirtualList),
                Self::Showcase(Example::List),
                Self::Showcase(Example::Avatar),
                Self::Showcase(Example::AvatarGroup),
                Self::Showcase(Example::Chip),
                Self::Showcase(Example::Tag),
                Self::Showcase(Example::Timeline),
                Self::Showcase(Example::Calendar),
                Self::Showcase(Example::DescriptionList),
                Self::Showcase(Example::CodeBlock),
                Self::Showcase(Example::MarkdownViewer),
                Self::Showcase(Example::ImageViewer),
                Self::Showcase(Example::StatisticCard),
            ],
        ),
        (
            "CHARTS",
            &[
                Self::Showcase(Example::LineChart),
                Self::Showcase(Example::AreaChart),
                Self::Showcase(Example::BarChart),
                Self::Showcase(Example::StackedBarChart),
                Self::Showcase(Example::PieChart),
                Self::Showcase(Example::DonutChart),
                Self::Showcase(Example::ScatterPlot),
                Self::Showcase(Example::Histogram),
                Self::Showcase(Example::Heatmap),
                Self::Showcase(Example::RadarChart),
                Self::Showcase(Example::Sparkline),
                Self::Showcase(Example::CandlestickChart),
            ],
        ),
        (
            "EDITOR",
            &[
                Self::Showcase(Example::DockSpace),
                Self::Showcase(Example::Inspector),
                Self::Showcase(Example::Hierarchy),
                Self::Showcase(Example::AssetBrowser),
                Self::Showcase(Example::LogViewer),
                Self::Showcase(Example::Console),
                Self::Showcase(Example::CodeEditor),
                Self::Showcase(Example::NodeGraph),
                Self::Showcase(Example::TimelineEditor),
                Self::Showcase(Example::CurveEditor),
                Self::Showcase(Example::GradientEditor),
                Self::Showcase(Example::VectorEdit),
                Self::Showcase(Example::TransformEdit),
                Self::Showcase(Example::LayerList),
                Self::Showcase(Example::Minimap),
            ],
        ),
        (
            "UTILITIES",
            &[
                Self::Showcase(Example::DragDrop),
                Self::Showcase(Example::History),
                Self::Showcase(Example::Clipboard),
                Self::Showcase(Example::Shortcut),
                Self::Showcase(Example::Selection),
                Self::Showcase(Example::SavedLayout),
                Self::Showcase(Example::Breakpoints),
                Self::Showcase(Example::Localization),
            ],
        ),
        (
            "FOUNDATIONS",
            &[
                Self::Colors,
                Self::Typography,
                Self::Icons,
                Self::Motion,
                Self::Spacing,
                Self::Elevation,
                Self::States,
                Self::Diagnostics,
            ],
        ),
    ];
    pub fn details(self) -> (&'static str, Lucide, &'static str) {
        match self {
            Self::Control(control) => control.details(),
            Self::Showcase(example) => example.details(),
            Self::Button => (
                "Button",
                Lucide::MousePointer,
                "Trigger an action with a click, tap, or key press.",
            ),
            Self::IconButton => (
                "Icon Button",
                Lucide::SquareMousePointer,
                "Give a compact action a tooltip and an accessible name.",
            ),
            Self::Checkbox => (
                "Checkbox",
                Lucide::SquareCheck,
                "Select an option independently of other choices.",
            ),
            Self::Switch => (
                "Switch",
                Lucide::ToggleRight,
                "Turn a preference on or off immediately.",
            ),
            Self::TextInput => (
                "Text Input",
                Lucide::TextCursorInput,
                "Edit a single line of text in a labeled field.",
            ),
            Self::Card => (
                "Card",
                Lucide::RectangleHorizontal,
                "Group related content on a bordered surface.",
            ),
            Self::Separator => (
                "Separator",
                Lucide::Minus,
                "Divide adjacent sections along the layout axis.",
            ),
            Self::Spacing => (
                "Spacing",
                Lucide::Minus,
                "The spacing scale in logical points.",
            ),
            Self::Elevation => (
                "Elevation",
                Lucide::RectangleHorizontal,
                "Compare surface colors and borders.",
            ),
            Self::States => (
                "States",
                Lucide::Shapes,
                "Compare enabled, busy, invalid and disabled controls.",
            ),
            Self::Diagnostics => (
                "Diagnostics",
                Lucide::SlidersHorizontal,
                "Inspect display metrics and theme contrast.",
            ),
            Self::Colors => (
                "Colors",
                Lucide::Palette,
                "Select a swatch to edit it or a hex value to copy it.",
            ),
            Self::Typography => (
                "Typography",
                Lucide::Type,
                "Inter for interface text and JetBrains Mono for code.",
            ),
            Self::Icons => (
                "Icons",
                Lucide::Shapes,
                "Search Lucide icons and select one to copy its Rust expression.",
            ),
            Self::Motion => (
                "Motion",
                Lucide::Sparkles,
                "Compare transitions and adjust interaction preferences.",
            ),
        }
    }
    pub fn foundation(self) -> bool {
        matches!(
            self,
            Self::Colors
                | Self::Typography
                | Self::Icons
                | Self::Motion
                | Self::Spacing
                | Self::Elevation
                | Self::States
                | Self::Diagnostics
        )
    }
    pub fn action(self) -> bool {
        matches!(self, Self::Button | Self::IconButton)
    }
    pub fn sized(self) -> bool {
        self.action() || matches!(self, Self::Checkbox | Self::Switch | Self::TextInput)
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Control(control) => control.label(),
            Self::Button => "Save changes",
            Self::IconButton => "Settings",
            Self::Checkbox => "Email notifications",
            Self::Switch => "Automatic updates",
            Self::TextInput => "Display name",
            Self::Card => "Workspace",
            _ => "",
        }
    }
}
pub const VARIANTS: [Variant; 6] = [
    Variant::Primary,
    Variant::Secondary,
    Variant::Outline,
    Variant::Ghost,
    Variant::Destructive,
    Variant::Link,
];
pub const SIZES: [Size; 5] = [
    Size::ExtraSmall,
    Size::Small,
    Size::Medium,
    Size::Large,
    Size::ExtraLarge,
];

#[derive(Serialize, Deserialize)]
pub struct Sample {
    pub page: Page,
    #[serde(default)]
    pub local: Option<Scheme>,
    pub label: String,
    pub size: Size,
    pub variant: Variant,
    pub disabled: bool,
    pub loading: bool,
    pub icon: bool,
    pub checked: bool,
    pub error: bool,
    pub padding: i8,
    #[serde(skip)]
    pub text: String,
    #[serde(skip)]
    pub clicks: usize,
    #[serde(skip)]
    pub demo: Demo,
    #[serde(skip)]
    pub showcase: Preview,
}
impl Default for Sample {
    fn default() -> Self {
        Self::new(Page::Button)
    }
}
impl Sample {
    pub fn new(page: Page) -> Self {
        Self {
            page,
            local: None,
            label: page.label().into(),
            size: Size::Medium,
            variant: Variant::Primary,
            disabled: false,
            loading: false,
            icon: true,
            checked: true,
            error: false,
            padding: 20,
            text: String::new(),
            clicks: 0,
            demo: Demo::default(),
            showcase: Preview::default(),
        }
    }
    pub fn preview_theme(&self, parent: Theme) -> Theme {
        self.local.map_or(parent, |scheme| Theme {
            scheme,
            colors: Theme::new(scheme).colors,
            ..parent
        })
    }
    pub fn preview(&mut self, ui: &mut Ui) {
        if self.local.is_some() {
            ui.with_theme(self.preview_theme(Theme::current(ui)), |ui| {
                self.preview_content(ui)
            });
        } else {
            self.preview_content(ui);
        }
    }
    fn preview_content(&mut self, ui: &mut Ui) {
        let enabled = !self.disabled;
        let label = self.label.as_str();
        match self.page {
            Page::Showcase(example) if example.chart() || example.editor() || example.utility() => {
                ui.push_id(example.details().0, |ui| {
                    example.render(ui, &mut self.showcase)
                });
            }
            Page::Showcase(example) => example.render(ui, &mut self.showcase),
            Page::Control(control) => {
                ui.add_enabled_ui(enabled, |ui| self.demo.show(ui, control, label));
            }
            Page::Button => {
                let mut b = Button::new(label)
                    .size(self.size)
                    .variant(self.variant)
                    .loading(self.loading);
                if self.icon {
                    b = b.icon(Lucide::Save);
                }
                if ui.add_enabled(enabled, b).clicked() {
                    self.clicks += 1;
                }
            }
            Page::IconButton => {
                if ui
                    .add_enabled(
                        enabled,
                        IconButton::new(Lucide::Settings, label)
                            .variant(self.variant)
                            .size(self.size)
                            .loading(self.loading),
                    )
                    .clicked()
                {
                    self.clicks += 1;
                }
            }
            Page::Switch => {
                ui.add_enabled(
                    enabled,
                    Switch::new(&mut self.checked).label(label).size(self.size),
                );
            }
            Page::Checkbox => {
                ui.add_enabled(
                    enabled,
                    Checkbox::new(&mut self.checked, label).size(self.size),
                );
            }
            Page::TextInput => {
                let mut input = TextInput::new(&mut self.text, label)
                    .hint("Enter a name")
                    .size(self.size);
                if self.error {
                    input = input.error("Choose another name");
                }
                ui.add_enabled(enabled, input);
            }
            Page::Card => {
                Card::new().padding(self.padding).show(ui, |ui| {
                    ui.label(Type::H3.text(label));
                    ui.weak("Last updated today");
                });
            }
            Page::Separator => {
                ui.label("Account");
                ui.add(Separator);
                ui.label("Preferences");
            }
            _ => {}
        }
    }
    pub fn code(&self) -> String {
        let code = self.base_code();
        match self.local {
            None => code,
            Some(scheme) => format!(
                "use egui_exekias::ThemeExt;\nlet scheme = egui_exekias::Scheme::{scheme:?};\nlet local = egui_exekias::Theme {{\n    scheme,\n    colors: egui_exekias::Theme::new(scheme).colors,\n    ..egui_exekias::Theme::current(ui)\n}};\nui.with_theme(local, |ui| {{\n{code}\n}});"
            ),
        }
    }
    fn base_code(&self) -> String {
        let label = &self.label;
        let mut prelude = String::from("use egui_exekias::prelude::*;\n\n");
        let mut widget = match self.page {
            Page::Showcase(example) => return self.showcase.code(example),
            Page::Control(control) => return control.snippet(label, self.disabled),
            Page::Button => format!("Button::new({label:?})"),
            Page::IconButton => format!("IconButton::new(icons::SETTINGS, {label:?})"),
            Page::Switch | Page::Checkbox => {
                prelude.push_str(&format!(
                    "// Keep this in app state between frames.\nlet mut checked = {};\n",
                    self.checked
                ));
                if self.page == Page::Switch {
                    format!("Switch::new(&mut checked).label({label:?})")
                } else {
                    format!("Checkbox::new(&mut checked, {label:?})")
                }
            }
            Page::TextInput => {
                prelude.push_str(
                    "// Keep this in app state between frames.\nlet mut name = String::new();\n",
                );
                format!("TextInput::new(&mut name, {label:?})\n        .hint(\"Enter a name\")")
            }
            Page::Card => {
                return format!(
                    "{prelude}Card::new().padding({}).show(ui, |ui| {{\n    ui.label(Type::H3.text({label:?}));\n    ui.weak(\"Last updated today\");\n}});",
                    self.padding
                );
            }
            Page::Separator => {
                return format!(
                    "{prelude}ui.label(\"Account\");\nui.add(Separator);\nui.label(\"Preferences\");"
                );
            }
            _ => return String::new(),
        };
        if self.page.action() {
            widget += &format!("\n        .variant(Variant::{:?})", self.variant);
            if self.page == Page::Button && self.icon {
                widget += "\n        .icon(icons::SAVE)";
            }
            if self.loading {
                widget += "\n        .loading(true)";
            }
        }
        if self.page == Page::TextInput && self.error {
            widget += "\n        .error(\"Choose another name\")";
        }
        widget += &format!("\n        .size(Size::{:?})", self.size);
        let add = if self.disabled {
            "add_enabled(false,"
        } else {
            "add("
        };
        format!("{prelude}ui.{add}\n    {widget},\n);")
    }
}
impl Page {
    pub fn usage(self) -> &'static str {
        match self {
            Self::Control(control) => control.usage(),
            Self::Showcase(example) => example.usage(),
            Self::Button => {
                "Use response.clicked() to run the action. Loading blocks repeat activation. Tab to focus, then press Space or Enter."
            }
            Self::IconButton => {
                "Give the icon a short action name for its tooltip and screen readers. Space and Enter activate it."
            }
            Self::Switch | Self::Checkbox => {
                "Keep the boolean in app state. Use a visible label and check response.changed() for updates. Press Space to toggle."
            }
            Self::TextInput => {
                "Keep the string in app state. Tab to focus the editor. Explain errors in words and check response.changed() for edits."
            }
            Self::Card => {
                "Compose widgets in the closure. The card adds no focus stop. Keep child controls in logical reading order."
            }
            Self::Separator => {
                "Place a divider between groups. Include headings so the grouping is clear without the line."
            }
            _ => "",
        }
    }
}
