use crate::{Size, Theme, Type};
use egui::{Response, Stroke, TextEdit, Ui, Widget, vec2};
/// Single-line native editor with a label and optional validation feedback.
#[must_use]
pub struct TextInput<'a> {
    value: &'a mut String,
    label: &'a str,
    hint: &'a str,
    error: Option<&'a str>,
    size: Size,
}
impl<'a> TextInput<'a> {
    /// Bind the editor and set its accessible label.
    pub fn new(value: &'a mut String, label: &'a str) -> Self {
        Self {
            value,
            label,
            hint: "",
            error: None,
            size: Size::Medium,
        }
    }
    /// Placeholder for an empty field.
    pub fn hint(mut self, hint: &'a str) -> Self {
        self.hint = hint;
        self
    }
    /// Display an error and highlight the field.
    pub fn error(mut self, message: &'a str) -> Self {
        self.error = Some(message);
        self
    }
    /// Control height.
    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }
}
impl Widget for TextInput<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let t = Theme::current(ui);
        ui.vertical(|ui| {
            let label = ui.label(Type::Label.text(self.label));
            let height = self.size.height(t);
            let width = ui.available_width();
            let margin =
                ((height - ui.text_style_height(&egui::TextStyle::Body)) * 0.5).max(1.) as i8;
            let r = ui
                .add(
                    TextEdit::singleline(self.value)
                        .hint_text(self.hint)
                        .margin(egui::Margin::symmetric(10, margin))
                        .desired_width(width)
                        .min_size(vec2(0., height)),
                )
                .labelled_by(label.id);
            if let Some(message) = self.error {
                ui.painter().rect_stroke(
                    r.rect,
                    t.radius,
                    Stroke::new(1., t.colors.destructive),
                    egui::StrokeKind::Inside,
                );
                let feedback = ui.colored_label(crate::Severity::Error.color(t), message);
                ui.ctx().accesskit_node_builder(r.id, |node| {
                    node.set_invalid(egui::accesskit::Invalid::True);
                    node.push_described_by(feedback.id.accesskit_id());
                });
            }
            crate::focus(ui, &r, r.rect, t.radius, t);
            r
        })
        .inner
    }
}
