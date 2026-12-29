use crate::controls::Control;
impl Control {
    pub fn snippet(self, label: &str, disabled: bool) -> String {
        let (state, body) = match self {
            Self::ToggleButton => (
                "let mut pinned = false;",
                r#"ui.add(ToggleButton::new(&mut pinned, LABEL));"#,
            ),
            Self::ButtonGroup => (
                "let mut selected = 0usize;",
                r#"ui.add(ButtonGroup::new(&mut selected, &["Day", "Week", "Month"]));"#,
            ),
            Self::SplitButton => (
                "",
                r#"let result = SplitButton::new(LABEL, &["Save draft", "Schedule"]).show(ui);
let publish = result.primary.clicked();
let alternative = result.alternative;"#,
            ),
            Self::FloatingActionButton => (
                "",
                r#"ui.add(FloatingActionButton::new(icons::Lucide::Plus, LABEL));"#,
            ),
            Self::Link => (
                "",
                r#"ui.add(Link::new(LABEL, "https://doc.rust-lang.org/"));"#,
            ),
            Self::CopyButton => ("", r#"ui.add(CopyButton::new(LABEL, "Exekias UI"));"#),
            Self::TextArea => (
                "let mut text = String::new();",
                r#"ui.add(TextArea::new(&mut text, LABEL).rows(4));"#,
            ),
            Self::PasswordInput => (
                "let mut text = String::new();",
                r#"ui.add(PasswordInput::new(&mut text, LABEL));"#,
            ),
            Self::NumberInput => (
                "let mut copies = 3i32;",
                r#"ui.add(NumberInput::new(&mut copies, 1..=99, LABEL));"#,
            ),
            Self::SearchInput => (
                "let mut text = String::new();",
                r#"ui.add(SearchInput::new(&mut text, LABEL));"#,
            ),
            Self::RadioGroup => (
                "let mut selected = 0usize;",
                r#"ui.add(RadioGroup::new(&mut selected, LABEL, &["Instant", "Daily", "Weekly"]));"#,
            ),
            Self::Slider => (
                "let mut volume = 65i32;",
                r#"ui.add(Slider::new(&mut volume, 0..=100).label(LABEL));"#,
            ),
            Self::RangeSlider => (
                "let mut range = [20.0_f32, 75.0];",
                r#"ui.add(RangeSlider::new(&mut range, 0.0..=100.0).label(LABEL));"#,
            ),
            Self::Select => (
                "let mut selected = 0usize;",
                r#"ui.add(Select::new(&mut selected, LABEL, &["Instant", "Daily", "Weekly"]));"#,
            ),
            Self::MultiSelect => (
                "let mut flags = [true, false, true];",
                r#"ui.add(MultiSelect::new(&mut flags, LABEL, &["Email", "Desktop", "Mobile"]));"#,
            ),
            Self::ComboBox => (
                "let mut selected = 0usize;",
                r#"ui.add(ComboBox::new(&mut selected, LABEL, &["Athena", "Apollo", "Hermes", "Iris"]));"#,
            ),
            Self::ColorPicker => (
                "let mut color = egui::Color32::from_rgb(86, 88, 222);",
                r#"ui.add(ColorPicker::new(&mut color, LABEL));"#,
            ),
            Self::DatePicker => (
                "// Enable the calendar feature.\nlet mut date = Date::new(2026, 6, 15).unwrap();",
                r#"ui.add(DatePicker::new(&mut date, LABEL));"#,
            ),
            Self::TimePicker => (
                "let mut time = [9_u8, 30];",
                r#"ui.add(TimePicker::new(&mut time, LABEL));"#,
            ),
            Self::FilePicker => (
                "// Enable the file-dialog feature.\nlet mut selection = FileSelection::default();",
                r#"ui.add(FilePicker::new(&mut selection, LABEL));"#,
            ),
            Self::TagInput => (
                "let mut text = String::new();\nlet mut tags = vec![String::from(\"Rust\"), String::from(\"egui\")];",
                r#"ui.add(TagInput::new(&mut tags, &mut text, LABEL));"#,
            ),
            Self::OtpInput => (
                "let mut text = String::new();",
                r#"ui.add(OtpInput::new(&mut text, LABEL).digits(6));"#,
            ),
            Self::Validation => (
                "let mut text = String::new();",
                r#"let mut result = Validation::default();
result.required("name", &text)
    .check("name", text.trim().chars().count() >= 3, "Use at least three characters");
let edited = ui.add(Field::new(TextInput::new(&mut text, LABEL))
    .description("At least three characters")
    .error(result.error("name")));
ui.add_enabled(result.is_valid() && !edited.changed(), Button::new("Save"));"#,
            ),
        };
        let mut code = String::from("use egui_exekias::prelude::*;\n\n");
        if !state.is_empty() {
            code.push_str("// Keep these values in app state.\n");
            code.push_str(state);
            code.push_str("\n\n");
        }
        let body = body.replace("LABEL", &format!("{label:?}"));
        if disabled {
            code.push_str("ui.add_enabled_ui(false, |ui| {\n    ");
            code.push_str(&body.replace('\n', "\n    "));
            code.push_str("\n});");
        } else {
            code.push_str(&body);
        }
        code
    }
}
