use crate::{Button, Variant, icons::Lucide};
use egui::{Response, Ui, Widget};

/// A clipboard action with a temporary confirmation.
pub struct CopyButton<'a> {
    label: &'a str,
    text: &'a str,
}
impl<'a> CopyButton<'a> {
    /// The payload is copied only on activation.
    pub fn new(label: &'a str, text: &'a str) -> Self {
        Self { label, text }
    }
}
impl Widget for CopyButton<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let id = ui.next_auto_id().with("copied-until");
        let now = ui.input(|i| i.time);
        let copied = ui
            .ctx()
            .data(|data| data.get_temp::<f64>(id).is_some_and(|end| now < end));
        let response = ui.add(
            Button::new(if copied { "Copied" } else { self.label })
                .icon(if copied { Lucide::Check } else { Lucide::Copy })
                .variant(Variant::Secondary),
        );
        if response.clicked() {
            crate::Clipboard::copy(ui.ctx(), self.text);
            ui.ctx().data_mut(|data| data.insert_temp(id, now + 1.5));
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_millis(1510));
        }
        response
    }
}
