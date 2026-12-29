use crate::{IconButton, Size, Theme, Type, icons::Lucide};
use egui::{Key, Margin, Response, TextEdit, Ui, Widget};

/// A multiline editor.
pub struct TextArea<'a> {
    value: &'a mut String,
    label: &'a str,
    rows: usize,
}
impl<'a> TextArea<'a> {
    /// Bind a multiline string.
    pub fn new(value: &'a mut String, label: &'a str) -> Self {
        Self {
            value,
            label,
            rows: 4,
        }
    }
    /// Preferred number of visible rows.
    pub fn rows(mut self, rows: usize) -> Self {
        self.rows = rows.max(1);
        self
    }
}
impl Widget for TextArea<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        ui.vertical(|ui| {
            let id = ui.label(Type::Label.text(self.label)).id;
            let r = ui
                .add(
                    TextEdit::multiline(self.value)
                        .desired_rows(self.rows)
                        .margin(10)
                        .desired_width(f32::INFINITY),
                )
                .labelled_by(id);
            let theme = Theme::current(ui);
            crate::focus(ui, &r, r.rect, theme.radius, theme);
            r
        })
        .inner
    }
}

/// A masked password editor with an explicit reveal toggle.
pub struct PasswordInput<'a> {
    value: &'a mut String,
    label: &'a str,
}
impl<'a> PasswordInput<'a> {
    /// Bind the password. Avoid persisting the value in application preferences.
    pub fn new(value: &'a mut String, label: &'a str) -> Self {
        Self { value, label }
    }
}
impl Widget for PasswordInput<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        editor(ui, self.value, self.label, true)
    }
}

/// A query editor with a clear action and Escape shortcut.
pub struct SearchInput<'a> {
    value: &'a mut String,
    label: &'a str,
}
impl<'a> SearchInput<'a> {
    /// Bind the search query.
    pub fn new(value: &'a mut String, label: &'a str) -> Self {
        Self { value, label }
    }
}
impl Widget for SearchInput<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        editor(ui, self.value, self.label, false)
    }
}

fn editor(ui: &mut Ui, value: &mut String, label: &str, password: bool) -> Response {
    ui.vertical(|ui| {
        let label_id = ui.label(Type::Label.text(label)).id;
        ui.horizontal(|ui| {
            let id = ui.next_auto_id().with("reveal");
            let visible = password
                && ui
                    .ctx()
                    .data(|data| data.get_temp::<bool>(id).unwrap_or(false));
            let t = Theme::current(ui);
            let width =
                (ui.available_width() - Size::Medium.height(t) - ui.spacing().item_spacing.x - 20.)
                    .max(1.);
            let mut r = ui
                .add(
                    TextEdit::singleline(value)
                        .password(password && !visible)
                        .hint_text(if password { "" } else { "Search…" })
                        .margin(Margin::symmetric(10, 8))
                        .desired_width(width),
                )
                .labelled_by(label_id);
            crate::focus(ui, &r, r.rect, t.radius, t);
            if password {
                let (icon, name) = if visible {
                    (Lucide::EyeOff, "Hide password")
                } else {
                    (Lucide::Eye, "Show password")
                };
                if ui.add(IconButton::new(icon, name)).clicked() {
                    ui.ctx().data_mut(|d| d.insert_temp(id, !visible));
                }
            } else {
                let clear = ui.add_enabled(
                    !value.is_empty(),
                    IconButton::new(Lucide::X, "Clear search"),
                );
                if r.enabled()
                    && !value.is_empty()
                    && (clear.clicked()
                        || ((r.has_focus() || r.lost_focus())
                            && ui.input(|i| i.key_pressed(Key::Escape))))
                {
                    value.clear();
                    r.mark_changed();
                    r.request_focus();
                }
            }
            r
        })
        .inner
    })
    .inner
}

/// A fixed-length numeric code editor that preserves leading zeroes.
pub struct OtpInput<'a> {
    value: &'a mut String,
    label: &'a str,
    digits: usize,
}
impl<'a> OtpInput<'a> {
    /// Accept six ASCII digits by default.
    pub fn new(value: &'a mut String, label: &'a str) -> Self {
        Self {
            value,
            label,
            digits: 6,
        }
    }
    /// Set the maximum code length.
    pub fn digits(mut self, digits: usize) -> Self {
        self.digits = digits.max(1);
        self
    }
}
impl Widget for OtpInput<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        ui.vertical(|ui| {
            let id = ui.label(Type::Label.text(self.label)).id;
            let r = ui
                .add(
                    TextEdit::singleline(self.value)
                        .font(egui::FontId::monospace(22.))
                        .margin(8)
                        .desired_width(f32::INFINITY),
                )
                .labelled_by(id);
            if r.changed() {
                self.value.retain(|c| c.is_ascii_digit());
                self.value.truncate(self.digits);
            }
            r
        })
        .inner
    }
}
