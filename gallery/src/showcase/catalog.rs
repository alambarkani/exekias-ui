use super::Example;
use egui_exekias::icons::Lucide;
impl Example {
    pub fn details(self) -> (&'static str, Lucide, &'static str) {
        match self {
            Self::DragDrop => (
                "Drag and Drop",
                Lucide::Layers,
                "Move a typed payload between containers.",
            ),
            Self::History => (
                "Undo and Redo",
                Lucide::Clock,
                "Step backward and forward through edits.",
            ),
            Self::Clipboard => (
                "Clipboard",
                Lucide::Copy,
                "Send text to the host and receive paste events.",
            ),
            Self::Shortcut => (
                "Shortcuts",
                Lucide::Command,
                "Use platform-aware keyboard commands.",
            ),
            Self::Selection => (
                "Selection",
                Lucide::List,
                "Select individual records or a range by stable key.",
            ),
            Self::SavedLayout => (
                "Saved Layout",
                Lucide::PanelLeft,
                "Save and restore a tab arrangement.",
            ),
            Self::Breakpoints => (
                "Breakpoints",
                Lucide::Grid2x2,
                "Adapt a layout to the available container width.",
            ),
            Self::Localization => (
                "Localization",
                Lucide::Globe,
                "Resolve translated messages with regional fallback.",
            ),
            Self::DockSpace => (
                "Dock Space",
                Lucide::PanelLeft,
                "Arrange panels in a resizable workspace.",
            ),
            Self::Inspector => ("Inspector", Lucide::List, "Group related property editors."),
            Self::Hierarchy => (
                "Hierarchy",
                Lucide::List,
                "Find and select nested scene objects.",
            ),
            Self::AssetBrowser => (
                "Asset Browser",
                Lucide::Box,
                "Search a collection of icon tiles.",
            ),
            Self::LogViewer => (
                "Log Viewer",
                Lucide::List,
                "Filter diagnostics by text and severity.",
            ),
            Self::Console => (
                "Console",
                Lucide::FileTerminal,
                "Submit app commands and recall history.",
            ),
            Self::CodeEditor => (
                "Code Editor",
                Lucide::Code,
                "Edit Rust with basic syntax highlighting.",
            ),
            Self::NodeGraph => (
                "Node Graph",
                Lucide::Grid2x2,
                "Move nodes and edit directed connections.",
            ),
            Self::TimelineEditor => (
                "Timeline Editor",
                Lucide::Clock,
                "Scrub a playhead and move keyframes.",
            ),
            Self::CurveEditor => (
                "Curve Editor",
                Lucide::ChartSpline,
                "Shape a cubic Bézier curve.",
            ),
            Self::GradientEditor => (
                "Gradient Editor",
                Lucide::Image,
                "Create a color ramp with editable stops.",
            ),
            Self::VectorEdit => (
                "Vector Editor",
                Lucide::Grid2x2,
                "Edit numeric components independently.",
            ),
            Self::TransformEdit => (
                "Transform Editor",
                Lucide::Box,
                "Edit position, rotation and scale together.",
            ),
            Self::LayerList => (
                "Layer List",
                Lucide::Layers,
                "Reorder layers and toggle visibility or locking.",
            ),
            Self::Minimap => (
                "Minimap",
                Lucide::Map,
                "Navigate a scene through an overview.",
            ),
            Self::LineChart => (
                "Line Chart",
                Lucide::ChartLine,
                "Compare successive observations over time.",
            ),
            Self::AreaChart => (
                "Area Chart",
                Lucide::ChartArea,
                "Trace volume against a zero baseline.",
            ),
            Self::BarChart => (
                "Bar Chart",
                Lucide::ChartColumn,
                "Compare signed values across categories.",
            ),
            Self::StackedBarChart => (
                "Stacked Bar Chart",
                Lucide::ChartColumnStacked,
                "Compare totals and contributions side by side.",
            ),
            Self::PieChart => (
                "Pie Chart",
                Lucide::ChartPie,
                "Show each category’s share of a total.",
            ),
            Self::DonutChart => (
                "Donut Chart",
                Lucide::ChartPie,
                "Show proportions around a central total.",
            ),
            Self::ScatterPlot => (
                "Scatter Plot",
                Lucide::ChartScatter,
                "Explore the relationship between two measurements.",
            ),
            Self::Histogram => (
                "Histogram",
                Lucide::ChartNoAxesColumn,
                "Group raw measurements into equal intervals.",
            ),
            Self::Heatmap => (
                "Heatmap",
                Lucide::Grid2x2,
                "Read patterns in a matrix of intensities.",
            ),
            Self::RadarChart => (
                "Radar Chart",
                Lucide::Radar,
                "Compare measurements on a shared radial scale.",
            ),
            Self::Sparkline => (
                "Sparkline",
                Lucide::Activity,
                "Embed a compact trend without axes.",
            ),
            Self::CandlestickChart => (
                "Candlestick Chart",
                Lucide::ChartCandlestick,
                "Inspect open, high, low and close for each interval.",
            ),
            Self::Table => ("Table", Lucide::Table2, "Align small datasets in columns."),
            Self::DataGrid => (
                "Data Grid",
                Lucide::Grid2x2,
                "Sort, filter and select rows in a resizable grid.",
            ),
            Self::VirtualList => (
                "Virtual List",
                Lucide::ListOrdered,
                "Browse 100,000 entries with fixed-height rows.",
            ),
            Self::List => (
                "List",
                Lucide::List,
                "Choose a collection from a short list.",
            ),
            Self::Avatar => (
                "Avatar",
                Lucide::User,
                "Identify a person by image or initials.",
            ),
            Self::AvatarGroup => (
                "Avatar Group",
                Lucide::Users,
                "Show contributors with an overflow count.",
            ),
            Self::Chip => ("Chip", Lucide::Check, "Toggle a filter in place."),
            Self::Tag => (
                "Tag",
                Lucide::Tag,
                "Label a record with a removable category.",
            ),
            Self::Timeline => ("Timeline", Lucide::Clock, "Trace a sequence of events."),
            Self::Calendar => (
                "Calendar",
                Lucide::Calendar,
                "Select a date in a month view.",
            ),
            Self::DescriptionList => (
                "Description List",
                Lucide::List,
                "Display labeled metadata for one item.",
            ),
            Self::CodeBlock => ("Code Block", Lucide::Code, "Read and copy a Rust snippet."),
            Self::MarkdownViewer => (
                "Markdown Viewer",
                Lucide::FileText,
                "Render formatted notes from Markdown.",
            ),
            Self::ImageViewer => ("Image Viewer", Lucide::Image, "Zoom and pan an image."),
            Self::StatisticCard => (
                "Statistic Card",
                Lucide::TrendingUp,
                "Summarize a metric and its change.",
            ),
            Self::Container => (
                "Container",
                Lucide::Box,
                "Constrain a section and inset its contents.",
            ),
            Self::Stack => (
                "Stack",
                Lucide::Layers,
                "Arrange children in a row or a column.",
            ),
            Self::Flex => (
                "Flex",
                Lucide::Columns3,
                "Divide available width between weighted columns.",
            ),
            Self::Grid => (
                "Grid",
                Lucide::Grid2x2,
                "Align related values in rows and columns.",
            ),
            Self::Spacer => (
                "Spacer",
                Lucide::MoveHorizontal,
                "Reserve space along the current layout axis.",
            ),
            Self::ScrollArea => (
                "Scroll Area",
                Lucide::ScrollText,
                "Scroll a long list inside a bounded region.",
            ),
            Self::ResizablePanel => (
                "Resizable Panel",
                Lucide::PanelLeftOpen,
                "Resize an edge panel by dragging its inner border.",
            ),
            Self::SplitView => (
                "Split View",
                Lucide::SquareSplitHorizontal,
                "Resize two panes with a shared divider.",
            ),
            Self::Collapsible => (
                "Collapsible",
                Lucide::ChevronDown,
                "Reveal more detail under a heading.",
            ),
            Self::Accordion => (
                "Accordion",
                Lucide::ListCollapse,
                "Expand one section at a time.",
            ),
            Self::AspectRatio => (
                "Aspect Ratio",
                Lucide::Ratio,
                "Keep a preview proportional as its width changes.",
            ),
            Self::Tabs => ("Tabs", Lucide::PanelTop, "Switch between related views."),
            Self::Sidebar => (
                "Sidebar",
                Lucide::PanelLeft,
                "Navigate vertically between application sections.",
            ),
            Self::NavigationBar => (
                "Navigation Bar",
                Lucide::Navigation,
                "Move between top-level destinations.",
            ),
            Self::Breadcrumbs => (
                "Breadcrumbs",
                Lucide::ChevronsRight,
                "Navigate back to an ancestor.",
            ),
            Self::Pagination => (
                "Pagination",
                Lucide::BookOpen,
                "Move between bounded result pages.",
            ),
            Self::MenuBar => ("Menu Bar", Lucide::Menu, "Group related menu commands."),
            Self::DropdownMenu => (
                "Dropdown Menu",
                Lucide::ChevronDown,
                "Offer actions from a compact menu button.",
            ),
            Self::ContextMenu => (
                "Context Menu",
                Lucide::MousePointer,
                "Right-click a target to reveal contextual commands.",
            ),
            Self::CommandPalette => (
                "Command Palette",
                Lucide::Command,
                "Search commands and run one with Enter.",
            ),
            Self::Stepper => (
                "Stepper",
                Lucide::ListOrdered,
                "Move through numbered stages.",
            ),
            Self::TreeView => (
                "Tree View",
                Lucide::FolderTree,
                "Explore nested groups and select a node.",
            ),
            Self::Toolbar => (
                "Toolbar",
                Lucide::Wrench,
                "Group common actions in a wrapping row.",
            ),
            Self::Alert => (
                "Alert",
                Lucide::Info,
                "Show persistent feedback next to the relevant content.",
            ),
            Self::Toast => (
                "Toast",
                Lucide::Bell,
                "Display transient feedback without blocking the task.",
            ),
            Self::NotificationCenter => (
                "Notification Center",
                Lucide::Inbox,
                "Review recent messages and dismiss individual entries.",
            ),
            Self::ProgressBar => (
                "Progress Bar",
                Lucide::Activity,
                "Represent the completed portion of a task.",
            ),
            Self::CircularProgress => (
                "Circular Progress",
                Lucide::CircleDot,
                "Show progress in a compact ring.",
            ),
            Self::Spinner => (
                "Spinner",
                Lucide::Loader,
                "Indicate a task of unknown duration.",
            ),
            Self::Skeleton => (
                "Skeleton",
                Lucide::Rows3,
                "Reserve room for content while it loads.",
            ),
            Self::LoadingOverlay => (
                "Loading Overlay",
                Lucide::Clock,
                "Block interaction with a pending section.",
            ),
            Self::EmptyState => (
                "Empty State",
                Lucide::Files,
                "Explain an empty collection and offer a next step.",
            ),
            Self::ErrorState => (
                "Error State",
                Lucide::CircleX,
                "Present a failure with a recovery action.",
            ),
            Self::Badge => (
                "Badge",
                Lucide::Tag,
                "Highlight a short status or category.",
            ),
            Self::StatusIndicator => (
                "Status Indicator",
                Lucide::Dot,
                "Pair a colored dot with a text description.",
            ),
            Self::Dialog => (
                "Dialog",
                Lucide::MessageSquare,
                "Focus attention on a short task.",
            ),
            Self::ConfirmationDialog => (
                "Confirmation Dialog",
                Lucide::TriangleAlert,
                "Ask for an explicit decision before continuing.",
            ),
            Self::Modal => (
                "Modal",
                Lucide::Square,
                "Build custom blocking content on egui's modal layer.",
            ),
            Self::Drawer => (
                "Drawer",
                Lucide::PanelRight,
                "Open a side surface for additional controls.",
            ),
            Self::Sheet => (
                "Sheet",
                Lucide::Rows3,
                "Offer a compact set of actions from the bottom edge.",
            ),
            Self::Popover => (
                "Popover",
                Lucide::MessageCircle,
                "Anchor interactive content to a button.",
            ),
            Self::Tooltip => ("Tooltip", Lucide::Info, "Explain a control on hover."),
            Self::HoverCard => (
                "Hover Card",
                Lucide::Contact,
                "Show a compact preview on hover.",
            ),
            Self::FloatingPanel => (
                "Floating Panel",
                Lucide::PictureInPicture,
                "Move a nonblocking window independently.",
            ),
        }
    }
    pub fn usage(self) -> &'static str {
        match self {
            Self::DragDrop => {
                "Drag the task title to the other column or use Move. Use unique keys within each drag source scope."
            }
            Self::History => {
                "Commit once per user action. A new edit after undo discards the redo branch."
            }
            Self::Clipboard => {
                "Focus the field and use the platform paste shortcut. Some hosts require a direct keyboard gesture."
            }
            Self::Shortcut => {
                "The binding ignores repeat presses and focused text editors. Click the button to trigger the same action."
            }
            Self::Selection => {
                "Shift extends a range. Ctrl or Cmd toggles an item. The visible order defines the range."
            }
            Self::SavedLayout => {
                "Enable docking and serde. Rearrange tabs, save, change the layout and restore. The host stores the snapshot."
            }
            Self::Breakpoints => {
                "Resize the container with the slider to switch between one, two and three columns."
            }
            Self::Localization => {
                "Choose a locale. Missing regional strings fall back to the language and then the default catalog."
            }
            Self::DockSpace => {
                "Drag tabs to split or regroup them. This preview keeps panels inside the frame."
            }
            Self::Inspector => "Use separate sections for independent property groups.",
            Self::Hierarchy => "Search across collapsed branches. Keep keys unique.",
            Self::AssetBrowser => "Use the source index to inspect the selected asset.",
            Self::LogViewer => "Supply messages in chronological order.",
            Self::Console => "Type help, clear or a message. Up and Down recall commands.",
            Self::CodeEditor => "Tab indents. The native undo shortcut reverts edits.",
            Self::NodeGraph => {
                "Click a right port then a left port to toggle a link. Drag nodes or use arrow keys."
            }
            Self::TimelineEditor => {
                "Drag the track to scrub or drag a keyframe to change its time."
            }
            Self::CurveEditor => {
                "Drag the two tangent handles. Use Curve::sample to evaluate the normalized path."
            }
            Self::GradientEditor => {
                "Click the ramp to insert a stop. Select a handle to edit or remove it."
            }
            Self::VectorEdit => "Drag a number or click to enter a precise value.",
            Self::TransformEdit => "Angles use degrees. Reset returns the identity transform.",
            Self::LayerList => {
                "Keep selection keyed by layer ID. Apply visibility and locking in the host."
            }
            Self::Minimap => "Click or drag to recenter the normalized viewport.",
            Self::LineChart => {
                "Use uniformly spaced values. Missing samples leave gaps in the line."
            }
            Self::AreaChart => "Use the fill to emphasize magnitude. Signed data can cross zero.",
            Self::BarChart => "Use short labels. Negative values extend below the baseline.",
            Self::StackedBarChart => {
                "Pass one series per layer. Keep category order consistent across layers."
            }
            Self::PieChart => {
                "Use a small number of positive weights. Hover for amounts and percentages."
            }
            Self::DonutChart => "Supply raw amounts so the center shows their sum.",
            Self::ScatterPlot => {
                "Each pair contains numeric x and y coordinates. Hover to inspect both."
            }
            Self::Histogram => {
                "Choose a bin count in Properties. The final interval includes its upper endpoint."
            }
            Self::Heatmap => "Rows are ordered from top to bottom. Hover a cell to see its value.",
            Self::RadarChart => {
                "Use three or more nonnegative values in comparable units. The largest value sets the radius."
            }
            Self::Sparkline => "Use the surrounding text to describe the unit and interval.",
            Self::CandlestickChart => {
                "Keep open and close within the high and low bounds. Invalid intervals are skipped."
            }
            Self::Table => {
                "Enable tables. Use a remainder column for labels and a fixed width for short values."
            }
            Self::DataGrid => {
                "Enable tables. Click a header to sort or drag its edge to resize. Shift selects a range and Ctrl or Cmd toggles a row."
            }
            Self::VirtualList => {
                "Keep row heights uniform. Load or format only the records in the callback."
            }
            Self::List => {
                "Store the selected index in your application. Use a virtual list for long collections."
            }
            Self::Avatar => "Supply a full name for the fallback initials and hover label.",
            Self::AvatarGroup => "Limit the number of visible portraits to fit the space.",
            Self::Chip => "Read the selected state to update the surrounding view.",
            Self::Tag => "The app owns the tag and decides what happens on removal.",
            Self::Timeline => "Pass time and event pairs in display order.",
            Self::Calendar => "Enable calendar. Browse adjacent months without committing a date.",
            Self::DescriptionList => "Use short labels and related values.",
            Self::CodeBlock => {
                "Use CodeBlock::new for plain text or CodeBlock::rust for basic highlighting."
            }
            Self::MarkdownViewer => {
                "Enable markdown. Retain the cache between frames and use trusted content."
            }
            Self::ImageViewer => {
                "Install a loader for the image format and keep the zoom factor in app state."
            }
            Self::StatisticCard => {
                "Pass the signed percentage change and name the comparison period."
            }
            Self::Container => {
                "Set a maximum inner width and padding. The container respects the available width."
            }
            Self::Stack => {
                "Use vertical or horizontal stacks. Enable wrapping on narrow horizontal rows."
            }
            Self::Flex => {
                "Weights define proportions after gaps. The callback receives each original column index."
            }
            Self::Grid => "Assign a stable grid ID and finish each row with end_row().",
            Self::Spacer => "Use points for deliberate spacing between neighboring controls.",
            Self::ScrollArea => {
                "For many fixed-height entries, use show_rows so only visible items are rendered."
            }
            Self::ResizablePanel => {
                "Add edge panels before the central content. Give each panel a unique ID."
            }
            Self::SplitView => {
                "Drag the divider or use arrow keys while focused. Double-click resets the split."
            }
            Self::Collapsible => {
                "Use an explicit ID salt when titles may repeat. Expansion lives in egui memory."
            }
            Self::Accordion => {
                "Keep an optional index in application state. Activating the open heading collapses it."
            }
            Self::AspectRatio => {
                "The ratio is width divided by height. Child content is clipped to the resulting rectangle."
            }
            Self::Tabs => {
                "Use Left, Right, Home and End to change the focused tab. Keep one selected index."
            }
            Self::Sidebar => {
                "Place the list in a bounded panel. Use Up and Down to select destinations."
            }
            Self::NavigationBar => {
                "Keep the external index aligned with your route list. Use Left and Right to switch."
            }
            Self::Breadcrumbs => {
                "The final entry is the current location. Handle the returned index to change routes."
            }
            Self::Pagination => {
                "Page indices start at zero. The pager clamps after a result set shrinks."
            }
            Self::MenuBar => {
                "Use the native menu container for nested menus. Close the popup after invoking an action."
            }
            Self::DropdownMenu => "Choose a menu item to run a command. Escape dismisses the menu.",
            Self::ContextMenu => {
                "Attach the menu to its target response. Provide keyboard access to important commands elsewhere."
            }
            Self::CommandPalette => {
                "Open with the button or Ctrl+Shift+P. Filter by typing, move with arrows and dismiss with Escape."
            }
            Self::Stepper => {
                "Keep the selected step in application state. Validate required inputs before advancing the workflow."
            }
            Self::TreeView => {
                "Give nodes stable keys independent of labels. Use disclosure arrows to expand and collapse branches."
            }
            Self::Toolbar => {
                "Use descriptive names for icon-only tools. The bar wraps when the available width shrinks."
            }
            Self::Alert => "Pair a severity with explanatory text. Avoid relying on color alone.",
            Self::Toast => {
                "Keep one NotificationCenter in application state. Render the queue every frame so toasts expire."
            }
            Self::NotificationCenter => {
                "Messages outlive transient toasts. The center keeps the most recent 100 messages."
            }
            Self::ProgressBar => {
                "Pass a value from zero to one. Only use a percentage when total work is known."
            }
            Self::CircularProgress => {
                "Use a fractional value. A visible percentage also exposes progress without relying on color."
            }
            Self::Spinner => {
                "Supply a readable description. The spinner stays static with reduced motion."
            }
            Self::Skeleton => {
                "Match placeholder sizes to the final layout. Reduced motion disables the pulse."
            }
            Self::LoadingOverlay => {
                "Use the switch to compare available and busy states. The closure still runs while disabled."
            }
            Self::EmptyState => "Use the action closure to start creating content.",
            Self::ErrorState => {
                "Explain the failure and offer a useful recovery action instead of a generic error code."
            }
            Self::Badge => {
                "Keep badge text short. Select a severity to change the associated color."
            }
            Self::StatusIndicator => "Describe the actual state alongside its color.",
            Self::Dialog => {
                "Keep the open flag in app state. The close button, Escape and a backdrop click all dismiss the dialog."
            }
            Self::ConfirmationDialog => {
                "Only Some(true) approves the action. Escape, the backdrop and Cancel reject it."
            }
            Self::Modal => {
                "Use the native modal response for custom dismissal. Use Dialog for automatic focus restoration and a title."
            }
            Self::Drawer => {
                "Keep preferences in caller state so the drawer can close without losing edits."
            }
            Self::Sheet => {
                "Use a sheet for short, related choices. Escape dismisses it without selecting."
            }
            Self::Popover => "Click the anchor again, click outside or press Escape to dismiss.",
            Self::Tooltip => {
                "Use supplemental information only. Keep the primary action name visible or accessible."
            }
            Self::HoverCard => {
                "Keep essential content available through a click or keyboard action as well."
            }
            Self::FloatingPanel => {
                "Assign a unique window ID if two windows share a title. Drag the title bar to reposition."
            }
        }
    }
    pub fn height(self) -> f32 {
        match self {
            Self::DragDrop => 167.,
            Self::History => 130.,
            Self::Clipboard => 135.,
            Self::Shortcut => 99.,
            Self::Selection => 173.,
            Self::SavedLayout => 265.,
            Self::Breakpoints => 157.,
            Self::Localization => 110.,
            Self::DockSpace => 265.,
            Self::Inspector => 145.,
            Self::Hierarchy => 205.,
            Self::AssetBrowser => 186.,
            Self::LogViewer => 184.,
            Self::Console => 202.,
            Self::CodeEditor => 216.,
            Self::NodeGraph => 246.,
            Self::TimelineEditor => 136.,
            Self::CurveEditor => 205.,
            Self::GradientEditor => 156.,
            Self::VectorEdit => 45.,
            Self::TransformEdit => 286.,
            Self::LayerList => 131.,
            Self::Minimap => 153.,
            Self::LineChart => 278.,
            Self::AreaChart => 278.,
            Self::BarChart => 278.,
            Self::StackedBarChart => 278.,
            Self::PieChart => 278.,
            Self::DonutChart => 278.,
            Self::ScatterPlot => 278.,
            Self::Histogram => 278.,
            Self::Heatmap => 278.,
            Self::RadarChart => 278.,
            Self::Sparkline => 105.,
            Self::CandlestickChart => 278.,
            Self::Table => 142.,
            Self::DataGrid => 325.,
            Self::VirtualList => 166.,
            Self::List => 128.,
            Self::Avatar => 56.,
            Self::AvatarGroup => 36.,
            Self::Chip => 34.,
            Self::Tag => 35.,
            Self::Timeline => 130.,
            Self::Calendar => 308.,
            Self::DescriptionList => 112.,
            Self::CodeBlock => 165.,
            Self::MarkdownViewer => 174.,
            Self::ImageViewer => 220.,
            Self::StatisticCard => 134.,
            Self::Container => 92.,
            Self::Stack => 92.,
            Self::Flex => 60.,
            Self::Grid => 106.,
            Self::Spacer => 38.,
            Self::ScrollArea => 136.,
            Self::ResizablePanel => 140.,
            Self::SplitView => 130.,
            Self::Collapsible => 86.,
            Self::Accordion => 150.,
            Self::AspectRatio => 153.,
            Self::Tabs => 84.,
            Self::Sidebar => 124.,
            Self::NavigationBar => 54.,
            Self::Breadcrumbs => 72.,
            Self::Pagination => 44.,
            Self::MenuBar => 74.,
            Self::DropdownMenu => 80.,
            Self::ContextMenu => 80.,
            Self::CommandPalette => 86.,
            Self::Stepper => 62.,
            Self::TreeView => 155.,
            Self::Toolbar => 100.,
            Self::Alert => 92.,
            Self::Toast => 52.,
            Self::NotificationCenter => 204.,
            Self::ProgressBar => 36.,
            Self::CircularProgress => 78.,
            Self::Spinner => 42.,
            Self::Skeleton => 76.,
            Self::LoadingOverlay => 118.,
            Self::EmptyState => 142.,
            Self::ErrorState => 142.,
            Self::Badge => 32.,
            Self::StatusIndicator => 38.,
            Self::Dialog => 50.,
            Self::ConfirmationDialog => 88.,
            Self::Modal => 52.,
            Self::Drawer => 50.,
            Self::Sheet => 50.,
            Self::Popover => 50.,
            Self::Tooltip => 48.,
            Self::HoverCard => 48.,
            Self::FloatingPanel => 50.,
        }
    }
}
