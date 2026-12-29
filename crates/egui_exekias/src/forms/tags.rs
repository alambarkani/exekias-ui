use crate::{Button, IconButton, Size, Type, Variant, icons::Lucide};
use egui::{Key, Response, Ui, Widget};
/// Editable list of unique tags. Press Enter or use the add button to commit.
pub struct TagInput<'a> {
    tags: &'a mut Vec<String>,
    draft: &'a mut String,
    label: &'a str,
}
impl<'a> TagInput<'a> {
    /// Bind committed tags and an independent input buffer.
    pub fn new(tags: &'a mut Vec<String>, draft: &'a mut String, label: &'a str) -> Self {
        Self { tags, draft, label }
    }
}
impl Widget for TagInput<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        ui.vertical(|ui| {
            let id = ui.label(Type::Label.text(self.label)).id;
            let mut removed = None;
            if !self.tags.is_empty() {
                ui.horizontal_wrapped(|ui| {
                    for (index, tag) in self.tags.iter().enumerate() {
                        if ui
                            .add(
                                Button::new(tag)
                                    .icon(Lucide::X)
                                    .variant(Variant::Secondary)
                                    .size(Size::Small),
                            )
                            .on_hover_text(format!("Remove {tag}"))
                            .clicked()
                        {
                            removed = Some(index);
                        }
                    }
                });
            }
            let mut response = ui
                .horizontal(|ui| {
                    let width = (ui.available_width()
                        - Size::Medium.height(crate::Theme::current(ui))
                        - 32.)
                        .max(1.);
                    let mut r = ui
                        .add(
                            egui::TextEdit::singleline(self.draft)
                                .hint_text("Add a tag")
                                .margin(8)
                                .desired_width(width),
                        )
                        .labelled_by(id);
                    let tag = self.draft.trim();
                    let valid = !tag.is_empty() && !self.tags.iter().any(|s| s == tag);
                    let add = ui.add_enabled(valid, IconButton::new(Lucide::Plus, "Add tag"));
                    if r.enabled()
                        && valid
                        && (add.clicked()
                            || (r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter))))
                    {
                        self.tags.push(tag.to_string());
                        self.draft.clear();
                        r.mark_changed();
                        r.request_focus();
                    }
                    r
                })
                .inner;
            if let Some(index) = removed {
                self.tags.remove(index);
                response.mark_changed();
            }
            response
        })
        .inner
    }
}
