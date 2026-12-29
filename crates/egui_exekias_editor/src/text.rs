use egui::{Key, Response, ScrollArea, TextEdit, Ui, Widget};
use egui_exekias::{Severity, Theme, highlight_rust};

/// Scrollable Rust source editor with native undo and indentation.
pub struct CodeEditor<'a>(pub &'a mut String);
impl Widget for CodeEditor<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let colors = Theme::current(ui).colors;
        let width = ui.available_width();
        let height = ui.available_height();
        let mut layout = |ui: &Ui, text: &dyn egui::TextBuffer, _: f32| {
            ui.fonts_mut(|fonts| fonts.layout_job(highlight_rust(text.as_str(), colors)))
        };
        ScrollArea::both()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.add(
                    TextEdit::multiline(self.0)
                        .code_editor()
                        .desired_width(width)
                        .desired_rows(4)
                        .min_size(egui::vec2(0., (height - 12.).max(48.)))
                        .layouter(&mut layout),
                )
            })
            .inner
    }
}

/// Filterable log with explicit severity labels.
pub struct LogViewer<'a> {
    /// Chronological messages.
    pub entries: &'a [(Severity, &'a str)],
    /// Case-insensitive substring query.
    pub filter: &'a mut String,
    /// Restrict the view to errors.
    pub errors_only: &'a mut bool,
}
impl Widget for LogViewer<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = Theme::current(ui);
        let mut changed = false;
        let mut response = ui
            .vertical(|ui| {
                ui.horizontal(|ui| {
                    changed |= ui
                        .add(
                            TextEdit::singleline(self.filter)
                                .desired_width((ui.available_width() - 94.).max(40.))
                                .hint_text("Filter log"),
                        )
                        .changed();
                    changed |= ui.checkbox(self.errors_only, "Errors").changed();
                });
                let query = self.filter.trim().to_lowercase();
                ScrollArea::vertical().stick_to_bottom(true).show(ui, |ui| {
                    let mut any = false;
                    for &(severity, text) in self.entries {
                        if (*self.errors_only && severity != Severity::Error)
                            || !text.to_lowercase().contains(&query)
                        {
                            continue;
                        }
                        any = true;
                        let color = severity.color(theme);
                        ui.horizontal_top(|ui| {
                            ui.colored_label(color, format!("{severity:?}"));
                            ui.label(text);
                        });
                    }
                    if !any {
                        ui.weak("No matching messages");
                    }
                });
            })
            .response;
        if changed {
            response.mark_changed();
        }
        response
    }
}

/// An in-app command prompt. Only the host decides how to handle a submitted line.
#[derive(Default)]
pub struct Console {
    lines: std::collections::VecDeque<String>,
    history: Vec<String>,
    cursor: Option<usize>,
    input: String,
}
impl Console {
    /// Append a message to the most recent 512 output lines.
    pub fn print(&mut self, line: impl Into<String>) {
        if self.lines.len() == 512 {
            self.lines.pop_front();
        }
        self.lines.push_back(line.into());
    }
    /// Clear output while retaining command history.
    pub fn clear(&mut self) {
        self.lines.clear();
    }
    fn submit(&mut self) -> Option<String> {
        let line = std::mem::take(&mut self.input).trim().to_owned();
        self.cursor = None;
        if line.is_empty() {
            return None;
        }
        self.print(format!("> {line}"));
        if self.history.len() == 100 {
            self.history.remove(0);
        }
        self.history.push(line.clone());
        Some(line)
    }
    /// Return a command on Enter. Up and Down recall previously submitted commands.
    pub fn show(&mut self, ui: &mut Ui) -> Option<String> {
        let height = (ui.available_height() - 40.).max(34.);
        ScrollArea::vertical()
            .max_height(height)
            .auto_shrink([false, false])
            .stick_to_bottom(true)
            .show(ui, |ui| {
                for line in &self.lines {
                    ui.monospace(line);
                }
            });
        let edit = ui.add(
            TextEdit::singleline(&mut self.input)
                .font(egui::TextStyle::Monospace)
                .hint_text("Enter command")
                .desired_width(f32::INFINITY),
        );
        if edit.enabled() && edit.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
            edit.request_focus();
            return self.submit();
        }
        if edit.has_focus() && !self.history.is_empty() {
            let (up, down) =
                ui.input(|i| (i.key_pressed(Key::ArrowUp), i.key_pressed(Key::ArrowDown)));
            if up || down {
                let n = self.history.len();
                let index = self.cursor.unwrap_or(n);
                let index = if up {
                    index.saturating_sub(1)
                } else {
                    (index + 1).min(n)
                };
                self.cursor = (index < n).then_some(index);
                self.input = self.history.get(index).cloned().unwrap_or_default();
            }
        }
        None
    }
}
