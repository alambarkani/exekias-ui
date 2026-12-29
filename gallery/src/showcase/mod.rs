mod catalog;
mod charts;
mod data;
mod editor;
mod editor_state;
mod feedback;
mod layout;
mod navigation;
mod overlays;
mod preview;
mod utilities;
use egui::Ui;

pub use preview::Preview;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Example {
    DragDrop,
    History,
    Clipboard,
    Shortcut,
    Selection,
    SavedLayout,
    Breakpoints,
    Localization,
    DockSpace,
    Inspector,
    Hierarchy,
    AssetBrowser,
    LogViewer,
    Console,
    CodeEditor,
    NodeGraph,
    TimelineEditor,
    CurveEditor,
    GradientEditor,
    VectorEdit,
    TransformEdit,
    LayerList,
    Minimap,
    LineChart,
    AreaChart,
    BarChart,
    StackedBarChart,
    PieChart,
    DonutChart,
    ScatterPlot,
    Histogram,
    Heatmap,
    RadarChart,
    Sparkline,
    CandlestickChart,
    Table,
    DataGrid,
    VirtualList,
    List,
    Avatar,
    AvatarGroup,
    Chip,
    Tag,
    Timeline,
    Calendar,
    DescriptionList,
    CodeBlock,
    MarkdownViewer,
    ImageViewer,
    StatisticCard,
    Container,
    Stack,
    Flex,
    Grid,
    Spacer,
    ScrollArea,
    ResizablePanel,
    SplitView,
    Collapsible,
    Accordion,
    AspectRatio,
    Tabs,
    Sidebar,
    NavigationBar,
    Breadcrumbs,
    Pagination,
    MenuBar,
    DropdownMenu,
    ContextMenu,
    CommandPalette,
    Stepper,
    TreeView,
    Toolbar,
    Alert,
    Toast,
    NotificationCenter,
    ProgressBar,
    CircularProgress,
    Spinner,
    Skeleton,
    LoadingOverlay,
    EmptyState,
    ErrorState,
    Badge,
    StatusIndicator,
    Dialog,
    ConfirmationDialog,
    Modal,
    Drawer,
    Sheet,
    Popover,
    Tooltip,
    HoverCard,
    FloatingPanel,
}
impl Example {
    pub fn utility(self) -> bool {
        matches!(
            self,
            Self::DragDrop
                | Self::History
                | Self::Clipboard
                | Self::Shortcut
                | Self::Selection
                | Self::SavedLayout
                | Self::Breakpoints
                | Self::Localization
        )
    }

    pub fn editor(self) -> bool {
        matches!(
            self,
            Self::DockSpace
                | Self::Inspector
                | Self::Hierarchy
                | Self::AssetBrowser
                | Self::LogViewer
                | Self::Console
                | Self::CodeEditor
                | Self::NodeGraph
                | Self::TimelineEditor
                | Self::CurveEditor
                | Self::GradientEditor
                | Self::VectorEdit
                | Self::TransformEdit
                | Self::LayerList
                | Self::Minimap
        )
    }

    pub fn chart(self) -> bool {
        matches!(
            self,
            Self::LineChart
                | Self::AreaChart
                | Self::BarChart
                | Self::StackedBarChart
                | Self::PieChart
                | Self::DonutChart
                | Self::ScatterPlot
                | Self::Histogram
                | Self::Heatmap
                | Self::RadarChart
                | Self::Sparkline
                | Self::CandlestickChart
        )
    }
    pub fn chart_grid(self) -> bool {
        matches!(
            self,
            Self::LineChart
                | Self::AreaChart
                | Self::BarChart
                | Self::StackedBarChart
                | Self::ScatterPlot
                | Self::Histogram
                | Self::RadarChart
                | Self::CandlestickChart
        )
    }

    fn source(self) -> (&'static str, &'static str, &'static [&'static str]) {
        match self {
            Self::DragDrop => (include_str!("utilities.rs"), "drag_drop", &["checked"]),
            Self::History => (include_str!("utilities.rs"), "history", &["history"]),
            Self::Clipboard => (include_str!("utilities.rs"), "clipboard", &["outcome"]),
            Self::Shortcut => (include_str!("utilities.rs"), "shortcut", &["selected"]),
            Self::Selection => (include_str!("utilities.rs"), "selection", &["selection"]),
            Self::SavedLayout => (include_str!("utilities.rs"), "saved_layout", &["layout"]),
            Self::Breakpoints => (
                include_str!("utilities.rs"),
                "breakpoints",
                &["container_width"],
            ),
            Self::Localization => (include_str!("utilities.rs"), "localization", &["checked"]),
            Self::DockSpace => (include_str!("editor.rs"), "dock_space", &["dock"]),
            Self::Inspector => (
                include_str!("editor.rs"),
                "inspector",
                &["enabled", "vector"],
            ),
            Self::Hierarchy => (
                include_str!("editor.rs"),
                "hierarchy",
                &["target", "filter"],
            ),
            Self::AssetBrowser => (
                include_str!("editor.rs"),
                "asset_browser",
                &["target", "filter"],
            ),
            Self::LogViewer => (
                include_str!("editor.rs"),
                "log_viewer",
                &["filter", "error_only"],
            ),
            Self::Console => (include_str!("editor.rs"), "console", &["console"]),
            Self::CodeEditor => (include_str!("editor.rs"), "code_editor", &["source"]),
            Self::NodeGraph => (include_str!("editor.rs"), "node_graph", &["graph"]),
            Self::TimelineEditor => (
                include_str!("editor.rs"),
                "timeline_editor",
                &["time", "keys"],
            ),
            Self::CurveEditor => (include_str!("editor.rs"), "curve_editor", &["curve"]),
            Self::GradientEditor => (include_str!("editor.rs"), "gradient_editor", &["gradient"]),
            Self::VectorEdit => (include_str!("editor.rs"), "vector_edit", &["vector"]),
            Self::TransformEdit => (include_str!("editor.rs"), "transform_edit", &["transform"]),
            Self::LayerList => (
                include_str!("editor.rs"),
                "layer_list",
                &["layers", "target"],
            ),
            Self::Minimap => (include_str!("editor.rs"), "minimap", &["view"]),
            Self::LineChart => (
                include_str!("charts.rs"),
                "line_chart",
                &["interactive", "grid_lines"],
            ),
            Self::AreaChart => (
                include_str!("charts.rs"),
                "area_chart",
                &["interactive", "grid_lines"],
            ),
            Self::BarChart => (
                include_str!("charts.rs"),
                "bar_chart",
                &["interactive", "grid_lines"],
            ),
            Self::StackedBarChart => (
                include_str!("charts.rs"),
                "stacked_bar_chart",
                &["interactive", "grid_lines"],
            ),
            Self::PieChart => (include_str!("charts.rs"), "pie_chart", &["interactive"]),
            Self::DonutChart => (include_str!("charts.rs"), "donut_chart", &["interactive"]),
            Self::ScatterPlot => (
                include_str!("charts.rs"),
                "scatter_plot",
                &["interactive", "grid_lines"],
            ),
            Self::Histogram => (
                include_str!("charts.rs"),
                "histogram",
                &["interactive", "grid_lines", "bins"],
            ),
            Self::Heatmap => (include_str!("charts.rs"), "heatmap", &["interactive"]),
            Self::RadarChart => (
                include_str!("charts.rs"),
                "radar_chart",
                &["interactive", "grid_lines"],
            ),
            Self::Sparkline => (include_str!("charts.rs"), "sparkline", &["interactive"]),
            Self::CandlestickChart => (
                include_str!("charts.rs"),
                "candlestick_chart",
                &["interactive", "grid_lines"],
            ),
            Self::Table => (include_str!("data.rs"), "table", &[]),
            Self::DataGrid => (include_str!("data.rs"), "data_grid", &["grid", "checked"]),
            Self::VirtualList => (include_str!("data.rs"), "virtual_list", &[]),
            Self::List => (include_str!("data.rs"), "list", &["node"]),
            Self::Avatar => (include_str!("data.rs"), "avatar", &[]),
            Self::AvatarGroup => (include_str!("data.rs"), "avatar_group", &["limit"]),
            Self::Chip => (include_str!("data.rs"), "chip", &["checked"]),
            Self::Tag => (include_str!("data.rs"), "tag", &["checked"]),
            Self::Timeline => (include_str!("data.rs"), "timeline", &[]),
            Self::Calendar => (include_str!("data.rs"), "calendar", &["date"]),
            Self::DescriptionList => (include_str!("data.rs"), "description_list", &[]),
            Self::CodeBlock => (include_str!("data.rs"), "code_block", &[]),
            Self::MarkdownViewer => (include_str!("data.rs"), "markdown_viewer", &["cache"]),
            Self::ImageViewer => (include_str!("data.rs"), "image_viewer", &["zoom"]),
            Self::StatisticCard => (include_str!("data.rs"), "statistic_card", &[]),
            Self::Container => (include_str!("layout.rs"), "container", &["padding"]),
            Self::Stack => (include_str!("layout.rs"), "stack", &["gap"]),
            Self::Flex => (include_str!("layout.rs"), "flex", &["gap"]),
            Self::Grid => (include_str!("layout.rs"), "grid", &["gap"]),
            Self::Spacer => (include_str!("layout.rs"), "spacer", &["gap"]),
            Self::ScrollArea => (include_str!("layout.rs"), "scroll_area", &[]),
            Self::ResizablePanel => (include_str!("layout.rs"), "resizable_panel", &[]),
            Self::SplitView => (include_str!("layout.rs"), "split_view", &["fraction"]),
            Self::Collapsible => (include_str!("layout.rs"), "collapsible", &[]),
            Self::Accordion => (include_str!("layout.rs"), "accordion", &["section"]),
            Self::AspectRatio => (include_str!("layout.rs"), "aspect_ratio", &[]),
            Self::Tabs => (include_str!("navigation.rs"), "tabs", &["selected"]),
            Self::Sidebar => (include_str!("navigation.rs"), "sidebar", &["selected"]),
            Self::NavigationBar => (
                include_str!("navigation.rs"),
                "navigation_bar",
                &["selected"],
            ),
            Self::Breadcrumbs => (include_str!("navigation.rs"), "breadcrumbs", &["outcome"]),
            Self::Pagination => (include_str!("navigation.rs"), "pagination", &["page"]),
            Self::MenuBar => (include_str!("navigation.rs"), "menu_bar", &["outcome"]),
            Self::DropdownMenu => (include_str!("navigation.rs"), "dropdown_menu", &["outcome"]),
            Self::ContextMenu => (include_str!("navigation.rs"), "context_menu", &["outcome"]),
            Self::CommandPalette => (
                include_str!("navigation.rs"),
                "command_palette",
                &["palette", "outcome"],
            ),
            Self::Stepper => (include_str!("navigation.rs"), "stepper", &["selected"]),
            Self::TreeView => (include_str!("navigation.rs"), "tree_view", &["node"]),
            Self::Toolbar => (include_str!("navigation.rs"), "toolbar", &["outcome"]),
            Self::Alert => (include_str!("feedback.rs"), "alert", &["severity"]),
            Self::Toast => (
                include_str!("feedback.rs"),
                "toast",
                &["notifications", "severity"],
            ),
            Self::NotificationCenter => (
                include_str!("feedback.rs"),
                "notification_center",
                &["notifications", "severity"],
            ),
            Self::ProgressBar => (include_str!("feedback.rs"), "progress_bar", &["progress"]),
            Self::CircularProgress => (
                include_str!("feedback.rs"),
                "circular_progress",
                &["progress"],
            ),
            Self::Spinner => (include_str!("feedback.rs"), "spinner", &[]),
            Self::Skeleton => (include_str!("feedback.rs"), "skeleton", &["gap"]),
            Self::LoadingOverlay => (include_str!("feedback.rs"), "loading_overlay", &["busy"]),
            Self::EmptyState => (include_str!("feedback.rs"), "empty_state", &["outcome"]),
            Self::ErrorState => (include_str!("feedback.rs"), "error_state", &["outcome"]),
            Self::Badge => (include_str!("feedback.rs"), "badge", &["severity"]),
            Self::StatusIndicator => (
                include_str!("feedback.rs"),
                "status_indicator",
                &["severity"],
            ),
            Self::Dialog => (include_str!("overlays.rs"), "dialog", &["open"]),
            Self::ConfirmationDialog => (
                include_str!("overlays.rs"),
                "confirmation_dialog",
                &["open", "outcome"],
            ),
            Self::Modal => (include_str!("overlays.rs"), "modal", &["open"]),
            Self::Drawer => (include_str!("overlays.rs"), "drawer", &["open", "checked"]),
            Self::Sheet => (include_str!("overlays.rs"), "sheet", &["open", "outcome"]),
            Self::Popover => (include_str!("overlays.rs"), "popover", &["checked"]),
            Self::Tooltip => (include_str!("overlays.rs"), "tooltip", &[]),
            Self::HoverCard => (include_str!("overlays.rs"), "hover_card", &[]),
            Self::FloatingPanel => (
                include_str!("overlays.rs"),
                "floating_panel",
                &["open", "checked"],
            ),
        }
    }
    pub fn render(self, ui: &mut Ui, state: &mut Preview) {
        match self {
            Self::DragDrop => utilities::drag_drop(ui, &mut state.checked),
            Self::History => utilities::history(ui, &mut state.history),
            Self::Clipboard => utilities::clipboard(ui, &mut state.outcome),
            Self::Shortcut => utilities::shortcut(ui, &mut state.selected),
            Self::Selection => utilities::selection(ui, &mut state.selection),
            Self::SavedLayout => utilities::saved_layout(ui, &mut state.layout),
            Self::Breakpoints => utilities::breakpoints(ui, &mut state.container_width),
            Self::Localization => utilities::localization(ui, &mut state.checked),
            Self::DockSpace => editor::dock_space(ui, &mut state.editor.dock),
            Self::Inspector => {
                editor::inspector(ui, &mut state.editor.enabled, &mut state.editor.vector)
            }
            Self::Hierarchy => {
                editor::hierarchy(ui, &mut state.editor.target, &mut state.editor.filter)
            }
            Self::AssetBrowser => {
                editor::asset_browser(ui, &mut state.editor.target, &mut state.editor.filter)
            }
            Self::LogViewer => {
                editor::log_viewer(ui, &mut state.editor.filter, &mut state.editor.error_only)
            }
            Self::Console => editor::console(ui, &mut state.editor.console),
            Self::CodeEditor => editor::code_editor(ui, &mut state.editor.source),
            Self::NodeGraph => editor::node_graph(ui, &mut state.editor.graph),
            Self::TimelineEditor => {
                editor::timeline_editor(ui, &mut state.editor.time, &mut state.editor.keys)
            }
            Self::CurveEditor => editor::curve_editor(ui, &mut state.editor.curve),
            Self::GradientEditor => editor::gradient_editor(ui, &mut state.editor.gradient),
            Self::VectorEdit => editor::vector_edit(ui, &mut state.editor.vector),
            Self::TransformEdit => editor::transform_edit(ui, &mut state.editor.transform),
            Self::LayerList => {
                editor::layer_list(ui, &mut state.editor.layers, &mut state.editor.target)
            }
            Self::Minimap => editor::minimap(ui, &mut state.editor.view),
            Self::LineChart => charts::line_chart(ui, state.interactive, state.grid_lines),
            Self::AreaChart => charts::area_chart(ui, state.interactive, state.grid_lines),
            Self::BarChart => charts::bar_chart(ui, state.interactive, state.grid_lines),
            Self::StackedBarChart => {
                charts::stacked_bar_chart(ui, state.interactive, state.grid_lines)
            }
            Self::PieChart => charts::pie_chart(ui, state.interactive),
            Self::DonutChart => charts::donut_chart(ui, state.interactive),
            Self::ScatterPlot => charts::scatter_plot(ui, state.interactive, state.grid_lines),
            Self::Histogram => {
                charts::histogram(ui, state.interactive, state.grid_lines, state.bins)
            }
            Self::Heatmap => charts::heatmap(ui, state.interactive),
            Self::RadarChart => charts::radar_chart(ui, state.interactive, state.grid_lines),
            Self::Sparkline => charts::sparkline(ui, state.interactive),
            Self::CandlestickChart => {
                charts::candlestick_chart(ui, state.interactive, state.grid_lines)
            }
            Self::Table => data::table(ui),
            Self::DataGrid => data::data_grid(ui, &mut state.grid, &mut state.checked),
            Self::VirtualList => data::virtual_list(ui),
            Self::List => data::list(ui, &mut state.node),
            Self::Avatar => data::avatar(ui),
            Self::AvatarGroup => data::avatar_group(ui, &mut state.limit),
            Self::Chip => data::chip(ui, &mut state.checked),
            Self::Tag => data::tag(ui, &mut state.checked),
            Self::Timeline => data::timeline(ui),
            Self::Calendar => data::calendar(ui, &mut state.date),
            Self::DescriptionList => data::description_list(ui),
            Self::CodeBlock => data::code_block(ui),
            Self::MarkdownViewer => data::markdown_viewer(ui, &mut state.cache),
            Self::ImageViewer => data::image_viewer(ui, &mut state.zoom),
            Self::StatisticCard => data::statistic_card(ui),
            Self::Container => layout::container(ui, state.padding),
            Self::Stack => layout::stack(ui, state.gap),
            Self::Flex => layout::flex(ui, state.gap),
            Self::Grid => layout::grid(ui, state.gap),
            Self::Spacer => layout::spacer(ui, state.gap),
            Self::ScrollArea => layout::scroll_area(ui),
            Self::ResizablePanel => layout::resizable_panel(ui),
            Self::SplitView => layout::split_view(ui, &mut state.fraction),
            Self::Collapsible => layout::collapsible(ui),
            Self::Accordion => layout::accordion(ui, &mut state.section),
            Self::AspectRatio => layout::aspect_ratio(ui),
            Self::Tabs => navigation::tabs(ui, &mut state.selected),
            Self::Sidebar => navigation::sidebar(ui, &mut state.selected),
            Self::NavigationBar => navigation::navigation_bar(ui, &mut state.selected),
            Self::Breadcrumbs => navigation::breadcrumbs(ui, &mut state.outcome),
            Self::Pagination => navigation::pagination(ui, &mut state.page),
            Self::MenuBar => navigation::menu_bar(ui, &mut state.outcome),
            Self::DropdownMenu => navigation::dropdown_menu(ui, &mut state.outcome),
            Self::ContextMenu => navigation::context_menu(ui, &mut state.outcome),
            Self::CommandPalette => {
                navigation::command_palette(ui, &mut state.palette, &mut state.outcome)
            }
            Self::Stepper => navigation::stepper(ui, &mut state.selected),
            Self::TreeView => navigation::tree_view(ui, &mut state.node),
            Self::Toolbar => navigation::toolbar(ui, &mut state.outcome),
            Self::Alert => feedback::alert(ui, state.severity),
            Self::Toast => feedback::toast(ui, &mut state.notifications, state.severity),
            Self::NotificationCenter => {
                feedback::notification_center(ui, &mut state.notifications, state.severity)
            }
            Self::ProgressBar => feedback::progress_bar(ui, state.progress),
            Self::CircularProgress => feedback::circular_progress(ui, state.progress),
            Self::Spinner => feedback::spinner(ui),
            Self::Skeleton => feedback::skeleton(ui, state.gap),
            Self::LoadingOverlay => feedback::loading_overlay(ui, &mut state.busy),
            Self::EmptyState => feedback::empty_state(ui, &mut state.outcome),
            Self::ErrorState => feedback::error_state(ui, &mut state.outcome),
            Self::Badge => feedback::badge(ui, state.severity),
            Self::StatusIndicator => feedback::status_indicator(ui, state.severity),
            Self::Dialog => overlays::dialog(ui, &mut state.open),
            Self::ConfirmationDialog => {
                overlays::confirmation_dialog(ui, &mut state.open, &mut state.outcome)
            }
            Self::Modal => overlays::modal(ui, &mut state.open),
            Self::Drawer => overlays::drawer(ui, &mut state.open, &mut state.checked),
            Self::Sheet => overlays::sheet(ui, &mut state.open, &mut state.outcome),
            Self::Popover => overlays::popover(ui, &mut state.checked),
            Self::Tooltip => overlays::tooltip(ui),
            Self::HoverCard => overlays::hover_card(ui),
            Self::FloatingPanel => {
                overlays::floating_panel(ui, &mut state.open, &mut state.checked)
            }
        }
    }
}
