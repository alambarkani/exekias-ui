use crate::{Button, Card, Colors, Separator, Size, Theme, Type, Variant, icons::Lucide};
use egui::{Align, FontId, Layout, Response, TextFormat, Ui, Widget, text::LayoutJob};

/// Selectable monospaced text with a copy action and optional Rust highlighting.
pub struct CodeBlock<'a> {
    source: &'a str,
    rust: bool,
}
impl<'a> CodeBlock<'a> {
    /// Render plain code, keeping whitespace intact.
    pub fn new(source: &'a str) -> Self {
        Self {
            source,
            rust: false,
        }
    }
    /// Highlight Rust strings, line comments, types and common keywords.
    pub fn rust(source: &'a str) -> Self {
        Self { source, rust: true }
    }
}
impl Widget for CodeBlock<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let c = Theme::current(ui).colors;
        let id = ui.next_auto_id().with("code-copied");
        Card::new()
            .padding(16)
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.add(Lucide::CodeXml.size(17.).color(c.focus));
                    ui.label(Type::Label.text(if self.rust { "Rust" } else { "Code" }));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let now = ui.input(|i| i.time);
                        let copied = ui
                            .ctx()
                            .data(|d| d.get_temp::<f64>(id).is_some_and(|until| until > now));
                        if ui
                            .add(
                                Button::new(if copied { "Copied" } else { "Copy code" })
                                    .icon(if copied { Lucide::Check } else { Lucide::Copy })
                                    .variant(Variant::Ghost)
                                    .size(Size::Small),
                            )
                            .clicked()
                        {
                            ui.ctx().copy_text(self.source.to_owned());
                            ui.ctx().data_mut(|d| d.insert_temp(id, now + 1.5));
                            ui.ctx().request_repaint_after_secs(1.55);
                        }
                    });
                });
                ui.add(Separator);
                egui::ScrollArea::horizontal().show(ui, |ui| {
                    let job = if self.rust {
                        highlight_rust(self.source, c)
                    } else {
                        LayoutJob::simple(
                            self.source.to_owned(),
                            FontId::monospace(13.),
                            c.text,
                            f32::INFINITY,
                        )
                    };
                    ui.add(egui::Label::new(job).selectable(true).extend());
                });
            })
            .response
    }
}

/// Format the supported Rust tokens while preserving the original source.
pub fn highlight_rust(code: &str, colors: Colors) -> LayoutJob {
    let mut job = LayoutJob::default();
    let mut remaining = code;
    while !remaining.is_empty() {
        let (len, color) = if remaining.starts_with("//") {
            (
                remaining.find('\n').unwrap_or(remaining.len()),
                colors.secondary,
            )
        } else if let Some(string) = remaining.strip_prefix('"') {
            let mut escaped = false;
            let end = string
                .char_indices()
                .find(|&(_, c)| {
                    if c == '"' && !escaped {
                        return true;
                    }
                    escaped = c == '\\' && !escaped;
                    false
                })
                .map_or(remaining.len(), |(i, _)| i + 2);
            (end, colors.success)
        } else {
            let word = remaining
                .split(|c: char| !c.is_alphanumeric() && c != '_')
                .next()
                .unwrap_or_default();
            let color = match word {
                "use" | "let" | "mut" | "true" | "false" => colors.focus,
                _ if word.starts_with(char::is_uppercase) => colors.info,
                _ => colors.text,
            };
            (
                word.len().max(remaining.chars().next().unwrap().len_utf8()),
                color,
            )
        };
        let (token, rest) = remaining.split_at(len);
        job.append(token, 0., TextFormat::simple(FontId::monospace(13.), color));
        remaining = rest;
    }
    job
}
