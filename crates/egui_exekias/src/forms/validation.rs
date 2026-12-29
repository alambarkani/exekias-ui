use crate::{Theme, Type};
use egui::{Response, Ui, Widget};
use std::collections::BTreeMap;

/// Validation results for one pass. Rebuild after edits or on submission.
#[derive(Default, Debug)]
pub struct Validation<'a> {
    errors: BTreeMap<&'a str, &'a str>,
}
impl<'a> Validation<'a> {
    /// Record the first failed rule for a field.
    pub fn check(&mut self, field: &'a str, valid: bool, message: &'a str) -> &mut Self {
        if !valid {
            self.errors.entry(field).or_insert(message);
        }
        self
    }
    /// Reject empty or whitespace-only values.
    pub fn required(&mut self, field: &'a str, value: &str) -> &mut Self {
        self.check(field, !value.trim().is_empty(), "This field is required")
    }
    /// Find the first error for a field.
    pub fn error(&self, field: &str) -> Option<&'a str> {
        self.errors.get(field).copied()
    }
    /// True when all registered rules passed.
    pub fn is_valid(&self) -> bool {
        self.errors.is_empty()
    }
}

/// Add a description and validation feedback below any widget.
#[must_use]
pub struct Field<'a, W> {
    widget: W,
    description: Option<&'a str>,
    error: Option<&'a str>,
}
impl<'a, W: Widget> Field<'a, W> {
    /// Wrap a labeled control.
    pub fn new(widget: W) -> Self {
        Self {
            widget,
            description: None,
            error: None,
        }
    }
    /// Show a supporting instruction.
    pub fn description(mut self, text: &'a str) -> Self {
        self.description = Some(text);
        self
    }
    /// Show a validation message when present.
    pub fn error(mut self, message: Option<&'a str>) -> Self {
        self.error = message;
        self
    }
}
impl<W: Widget> Widget for Field<'_, W> {
    fn ui(self, ui: &mut Ui) -> Response {
        ui.vertical(|ui| {
            let r = ui.add(self.widget);
            let theme = Theme::current(ui);
            if let Some(text) = self.description {
                let hint = ui.label(Type::Caption.text(text).color(theme.colors.secondary));
                ui.ctx().accesskit_node_builder(r.id, |node| {
                    node.push_described_by(hint.id.accesskit_id())
                });
            }
            if let Some(message) = self.error {
                let feedback = ui.label(
                    Type::Label
                        .text(format!("Error: {message}"))
                        .color(crate::Severity::Error.color(theme)),
                );
                ui.ctx().accesskit_node_builder(r.id, |node| {
                    node.set_invalid(egui::accesskit::Invalid::True);
                    node.push_described_by(feedback.id.accesskit_id());
                });
            }
            r
        })
        .inner
    }
}
