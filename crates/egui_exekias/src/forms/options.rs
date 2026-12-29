use crate::{Checkbox, Type};
use egui::{PopupCloseBehavior, Response, Ui, Widget};

/// A single choice from a visible list.
pub struct RadioGroup<'a> {
    selected: &'a mut usize,
    label: &'a str,
    options: &'a [&'a str],
}
impl<'a> RadioGroup<'a> {
    /// Bind a zero-based selection.
    pub fn new(selected: &'a mut usize, label: &'a str, options: &'a [&'a str]) -> Self {
        Self {
            selected,
            label,
            options,
        }
    }
}
impl Widget for RadioGroup<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let before = *self.selected;
        let mut r = ui
            .vertical(|ui| {
                ui.label(Type::Label.text(self.label));
                for (i, option) in self.options.iter().enumerate() {
                    ui.radio_value(self.selected, i, *option);
                }
            })
            .response;
        if before != *self.selected {
            r.mark_changed();
        }
        r
    }
}

/// A single-choice popup.
pub struct Select<'a> {
    selected: &'a mut usize,
    label: &'a str,
    options: &'a [&'a str],
}
impl<'a> Select<'a> {
    /// Bind an index. Invalid indices display a placeholder.
    pub fn new(selected: &'a mut usize, label: &'a str, options: &'a [&'a str]) -> Self {
        Self {
            selected,
            label,
            options,
        }
    }
    fn show(self, ui: &mut Ui, search: bool) -> Response {
        let before = *self.selected;
        let id = ui.next_auto_id().with("query");
        let mut r = ui
            .vertical(|ui| {
                let name = ui.label(Type::Label.text(self.label));
                let current = self
                    .options
                    .get(*self.selected)
                    .copied()
                    .unwrap_or("Choose…");
                let popup = egui::ComboBox::from_id_salt(id.value())
                    .width(ui.available_width())
                    .selected_text(current)
                    .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
                    .show_ui(ui, |ui| {
                        let mut filter = String::new();
                        let mut submit = false;
                        if search {
                            let previous = ui.ctx().data(|d| d.get_temp::<String>(id));
                            let opened = previous.is_none();
                            let mut query = previous.unwrap_or_default();
                            let field = ui.add(
                                egui::TextEdit::singleline(&mut query)
                                    .hint_text("Filter options")
                                    .desired_width(f32::INFINITY),
                            );
                            if opened {
                                field.request_focus();
                            }
                            submit =
                                field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                            filter = query.to_lowercase();
                            ui.ctx().data_mut(|d| d.insert_temp(id, query));
                        }
                        let mut found = false;
                        for (index, option) in self.options.iter().enumerate() {
                            if !filter.is_empty() && !option.to_lowercase().contains(&filter) {
                                continue;
                            }
                            found = true;
                            if submit
                                || ui.selectable_value(self.selected, index, *option).clicked()
                            {
                                *self.selected = index;
                                ui.close();
                                break;
                            }
                        }
                        if !found {
                            ui.weak("No matches");
                        }
                    });
                if search && popup.inner.is_none() {
                    ui.ctx().data_mut(|d| d.remove::<String>(id));
                }
                popup.response.labelled_by(name.id)
            })
            .inner;
        if *self.selected != before {
            r.mark_changed();
        }
        r
    }
}
impl Widget for Select<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        self.show(ui, false)
    }
}

/// A searchable single-choice popup with a transient filter.
pub struct ComboBox<'a>(Select<'a>);
impl<'a> ComboBox<'a> {
    /// Bind a zero-based selection.
    pub fn new(selected: &'a mut usize, label: &'a str, options: &'a [&'a str]) -> Self {
        Self(Select::new(selected, label, options))
    }
}
impl Widget for ComboBox<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        self.0.show(ui, true)
    }
}

/// Popup with independent choices. Each flag corresponds to one label.
pub struct MultiSelect<'a> {
    selected: &'a mut [bool],
    label: &'a str,
    options: &'a [&'a str],
}
impl<'a> MultiSelect<'a> {
    /// Bind flags and labels. Only paired entries are shown.
    pub fn new(selected: &'a mut [bool], label: &'a str, options: &'a [&'a str]) -> Self {
        Self {
            selected,
            label,
            options,
        }
    }
}
impl Widget for MultiSelect<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        ui.vertical(|ui| {
            let name = ui.label(Type::Label.text(self.label));
            let count = self
                .selected
                .iter()
                .take(self.options.len())
                .filter(|&&v| v)
                .count();
            let mut changed = false;
            let mut r = egui::ComboBox::from_id_salt(ui.next_auto_id().value())
                .width(ui.available_width())
                .selected_text(format!("{count} selected"))
                .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
                .show_ui(ui, |ui| {
                    for (flag, label) in self.selected.iter_mut().zip(self.options) {
                        changed |= ui.add(Checkbox::new(flag, label)).changed();
                    }
                })
                .response
                .labelled_by(name.id);
            if changed {
                r.mark_changed();
            }
            r
        })
        .inner
    }
}
