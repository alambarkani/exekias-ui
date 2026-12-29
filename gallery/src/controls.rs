use egui_exekias::{icons::Lucide, prelude::*};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Control {
    ToggleButton,
    ButtonGroup,
    SplitButton,
    FloatingActionButton,
    Link,
    CopyButton,
    TextArea,
    PasswordInput,
    NumberInput,
    SearchInput,
    RadioGroup,
    Slider,
    RangeSlider,
    Select,
    MultiSelect,
    ComboBox,
    ColorPicker,
    DatePicker,
    TimePicker,
    FilePicker,
    TagInput,
    OtpInput,
    Validation,
}
impl Control {
    pub fn details(self) -> (&'static str, Lucide, &'static str) {
        match self {
            Self::ToggleButton => (
                "Toggle Button",
                Lucide::ToggleLeft,
                "Keep an action pressed until it is toggled again.",
            ),
            Self::ButtonGroup => (
                "Button Group",
                Lucide::Columns3,
                "Choose one display mode from a compact row.",
            ),
            Self::SplitButton => (
                "Split Button",
                Lucide::ChevronDown,
                "Offer a primary action and alternative commands.",
            ),
            Self::FloatingActionButton => (
                "Floating Action",
                Lucide::Plus,
                "Highlight a frequent action above a workspace.",
            ),
            Self::Link => (
                "Link",
                Lucide::Link,
                "Open a destination through the host browser.",
            ),
            Self::CopyButton => (
                "Copy Button",
                Lucide::Copy,
                "Send a value to the clipboard and show confirmation.",
            ),
            Self::TextArea => (
                "Text Area",
                Lucide::TextCursorInput,
                "Edit several lines of text.",
            ),
            Self::PasswordInput => (
                "Password Input",
                Lucide::Lock,
                "Mask a value and reveal it on demand.",
            ),
            Self::NumberInput => (
                "Number Input",
                Lucide::Hash,
                "Drag or type a bounded number.",
            ),
            Self::SearchInput => (
                "Search Input",
                Lucide::Search,
                "Edit a search query and clear it with Escape.",
            ),
            Self::RadioGroup => (
                "Radio Group",
                Lucide::CircleDot,
                "Choose one of several visible options.",
            ),
            Self::Slider => (
                "Slider",
                Lucide::SlidersHorizontal,
                "Adjust one value along a scale.",
            ),
            Self::RangeSlider => (
                "Range Slider",
                Lucide::SlidersHorizontal,
                "Set lower and upper limits on one track.",
            ),
            Self::Select => ("Select", Lucide::List, "Pick one value from a dropdown."),
            Self::MultiSelect => (
                "Multi Select",
                Lucide::ListChecks,
                "Choose several entries in one popup.",
            ),
            Self::ComboBox => (
                "Combobox",
                Lucide::ListFilter,
                "Filter options before selecting an item.",
            ),
            Self::ColorPicker => (
                "Color Picker",
                Lucide::Palette,
                "Pick a color with an alpha channel.",
            ),
            Self::DatePicker => (
                "Date Picker",
                Lucide::Calendar,
                "Choose a calendar day without a time zone.",
            ),
            Self::TimePicker => (
                "Time Picker",
                Lucide::Clock,
                "Edit hours and minutes in 24-hour time.",
            ),
            Self::FilePicker => (
                "File Picker",
                Lucide::FolderOpen,
                "Select one file without reading its contents.",
            ),
            Self::TagInput => (
                "Tag Input",
                Lucide::Tags,
                "Add unique tags and remove them individually.",
            ),
            Self::OtpInput => (
                "OTP Input",
                Lucide::KeyRound,
                "Enter a six-digit code, including leading zeroes.",
            ),
            Self::Validation => (
                "Form Validation",
                Lucide::ClipboardCheck,
                "Validate a required field before saving.",
            ),
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::ToggleButton => "Pin panel",
            Self::ButtonGroup => "",
            Self::SplitButton => "Publish",
            Self::FloatingActionButton => "Create",
            Self::Link => "Rust documentation",
            Self::CopyButton => "Copy name",
            Self::TextArea => "Project notes",
            Self::PasswordInput => "Password",
            Self::NumberInput => "Copies",
            Self::SearchInput => "Search projects",
            Self::RadioGroup => "Delivery",
            Self::Slider => "Volume",
            Self::RangeSlider => "Price range",
            Self::Select => "Delivery",
            Self::MultiSelect => "Notifications",
            Self::ComboBox => "Workspace",
            Self::ColorPicker => "Accent color",
            Self::DatePicker => "Start date",
            Self::TimePicker => "Reminder",
            Self::FilePicker => "Choose file",
            Self::TagInput => "Topics",
            Self::OtpInput => "Verification code",
            Self::Validation => "Workspace name",
        }
    }
    pub fn usage(self) -> &'static str {
        match self {
            Self::ToggleButton => {
                "Store the boolean across frames. Use changed() to handle a state change."
            }
            Self::ButtonGroup => {
                "Keep the selected index in app state. An unmatched index leaves the group unselected."
            }
            Self::SplitButton => {
                "Check primary.clicked() separately from alternative. The menu returns a zero-based index."
            }
            Self::FloatingActionButton => {
                "The preview renders inline. Use .show(ui.ctx(), egui::Id::unique(\"create\")) to anchor it to the viewport."
            }
            Self::Link => {
                "Use a descriptive label and enable link handling in your host. This example opens the Rust documentation."
            }
            Self::CopyButton => {
                "The host processes the clipboard command. The example copies Exekias UI."
            }
            Self::TextArea => "Set rows() for the initial height. Enter inserts a newline.",
            Self::PasswordInput => {
                "Use test data here. Keep secrets out of saved preferences and generated snippets."
            }
            Self::NumberInput => {
                "Click to type, or drag to adjust. Choose the numeric type to match your data."
            }
            Self::SearchInput => {
                "Filter application data when changed() is true. The clear button returns focus to the query."
            }
            Self::RadioGroup => {
                "Use a stable order for the options and preserve the selected index."
            }
            Self::Slider => "Drag the track or edit the displayed value directly.",
            Self::RangeSlider => "Drag either handle or edit Min and Max. Endpoints cannot cross.",
            Self::Select => {
                "Use an out-of-range index to show the placeholder until a choice is made."
            }
            Self::MultiSelect => {
                "Supply one flag for each choice. Click outside or press Escape to finish."
            }
            Self::ComboBox => {
                "Type in the popup to narrow the choices. Closing the popup resets the filter."
            }
            Self::ColorPicker => "Open the swatch to edit the color. The readout uses RGBA order.",
            Self::DatePicker => {
                "Enable the calendar feature. Use a civil date and confirm the choice in the popup."
            }
            Self::TimePicker => {
                "Store hours and minutes in a two-element array. Click each value to type."
            }
            Self::FilePicker => {
                "Enable the file-dialog feature. Keep FileSelection in app state and access its file handle after changed()."
            }
            Self::TagInput => "Press Enter or click + to add a tag. Activate a tag to remove it.",
            Self::OtpInput => {
                "Paste or type a test code. The widget filters non-digits. Verify the complete code in the application."
            }
            Self::Validation => {
                "Rebuild validation results each frame. The first failed rule supplies the field message."
            }
        }
    }

    pub fn height(self) -> f32 {
        match self {
            Self::RadioGroup | Self::TextArea | Self::Validation => 150.,
            Self::RangeSlider | Self::TagInput => 108.,
            Self::ToggleButton
            | Self::ButtonGroup
            | Self::SplitButton
            | Self::FloatingActionButton
            | Self::Link
            | Self::CopyButton => 42.,
            _ => 68.,
        }
    }
}
pub struct Demo {
    text: String,
    selected: usize,
    pinned: bool,
    flags: [bool; 3],
    volume: i32,
    range: [f32; 2],
    copies: i32,
    color: egui::Color32,
    date: Date,
    time: [u8; 2],
    selection: FileSelection,
    tags: Vec<String>,
    pub outcome: String,
}
impl Default for Demo {
    fn default() -> Self {
        Self {
            text: String::new(),
            selected: 0usize,
            pinned: false,
            flags: [true, false, true],
            volume: 65i32,
            range: [20.0_f32, 75.0],
            copies: 3i32,
            color: egui::Color32::from_rgb(86, 88, 222),
            date: Date::new(2026, 6, 15).unwrap(),
            time: [9_u8, 30],
            selection: FileSelection::default(),
            tags: vec![String::from("Rust"), String::from("egui")],
            outcome: String::new(),
        }
    }
}
impl Demo {
    pub fn show(&mut self, ui: &mut egui::Ui, control: Control, label: &str) {
        let r = match control {
            Control::ToggleButton => ui.add(ToggleButton::new(&mut self.pinned, label)),
            Control::ButtonGroup => ui.add(ButtonGroup::new(
                &mut self.selected,
                &["Day", "Week", "Month"],
            )),
            Control::FloatingActionButton => {
                ui.add(FloatingActionButton::new(icons::Lucide::Plus, label))
            }
            Control::Link => ui.add(Link::new(label, "https://doc.rust-lang.org/")),
            Control::CopyButton => ui.add(CopyButton::new(label, "Exekias UI")),
            Control::TextArea => ui.add(TextArea::new(&mut self.text, label).rows(4)),
            Control::PasswordInput => ui.add(PasswordInput::new(&mut self.text, label)),
            Control::NumberInput => ui.add(NumberInput::new(&mut self.copies, 1..=99, label)),
            Control::SearchInput => ui.add(SearchInput::new(&mut self.text, label)),
            Control::RadioGroup => ui.add(RadioGroup::new(
                &mut self.selected,
                label,
                &["Instant", "Daily", "Weekly"],
            )),
            Control::Slider => ui.add(Slider::new(&mut self.volume, 0..=100).label(label)),
            Control::RangeSlider => {
                ui.add(RangeSlider::new(&mut self.range, 0.0..=100.0).label(label))
            }
            Control::Select => ui.add(Select::new(
                &mut self.selected,
                label,
                &["Instant", "Daily", "Weekly"],
            )),
            Control::MultiSelect => ui.add(MultiSelect::new(
                &mut self.flags,
                label,
                &["Email", "Desktop", "Mobile"],
            )),
            Control::ComboBox => ui.add(ComboBox::new(
                &mut self.selected,
                label,
                &["Athena", "Apollo", "Hermes", "Iris"],
            )),
            Control::ColorPicker => ui.add(ColorPicker::new(&mut self.color, label)),
            Control::DatePicker => ui.add(DatePicker::new(&mut self.date, label)),
            Control::TimePicker => ui.add(TimePicker::new(&mut self.time, label)),
            Control::FilePicker => ui.add(FilePicker::new(&mut self.selection, label)),
            Control::TagInput => ui.add(TagInput::new(&mut self.tags, &mut self.text, label)),
            Control::OtpInput => ui.add(OtpInput::new(&mut self.text, label).digits(6)),
            Control::SplitButton => {
                let actions = ["Save draft", "Schedule"];
                let split = SplitButton::new(label, &actions).show(ui);
                if let Some(index) = split.alternative {
                    self.outcome = actions[index].into();
                }
                split.primary
            }
            Control::Validation => {
                let mut result = Validation::default();
                result.required("name", &self.text).check(
                    "name",
                    self.text.trim().chars().count() >= 3,
                    "Use at least three characters",
                );
                let edited = ui.add(
                    Field::new(TextInput::new(&mut self.text, label))
                        .description("At least three characters")
                        .error(result.error("name")),
                );
                if edited.changed() {
                    self.outcome.clear();
                }
                ui.add_enabled(result.is_valid() && !edited.changed(), Button::new("Save"))
            }
        };
        if r.clicked()
            && matches!(
                control,
                Control::FloatingActionButton | Control::SplitButton | Control::Validation
            )
        {
            self.outcome = if control == Control::Validation {
                "Saved".into()
            } else {
                format!("{label} activated")
            };
        }
    }
}
