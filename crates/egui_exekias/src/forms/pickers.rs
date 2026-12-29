use crate::Type;
use egui::{Color32, Response, Ui, Widget};

/// A color swatch with an RGBA popup and hexadecimal readout.
pub struct ColorPicker<'a> {
    value: &'a mut Color32,
    label: &'a str,
}
impl<'a> ColorPicker<'a> {
    /// Bind a color.
    pub fn new(value: &'a mut Color32, label: &'a str) -> Self {
        Self { value, label }
    }
}
impl Widget for ColorPicker<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        ui.vertical(|ui| {
            let id = ui.label(Type::Label.text(self.label)).id;
            ui.horizontal(|ui| {
                let response = ui.color_edit_button_srgba(self.value).labelled_by(id);
                let [r, g, b, a] = self.value.to_srgba_unmultiplied();
                ui.monospace(format!("#{r:02X}{g:02X}{b:02X}{a:02X}"));
                response
            })
            .inner
        })
        .inner
    }
}

#[cfg(feature = "calendar")]
pub use jiff::civil::Date;
/// Calendar popup for a civil date.
#[cfg(feature = "calendar")]
pub struct DatePicker<'a> {
    value: &'a mut Date,
    label: &'a str,
}
#[cfg(feature = "calendar")]
impl<'a> DatePicker<'a> {
    /// Bind a date without a timezone.
    pub fn new(value: &'a mut Date, label: &'a str) -> Self {
        Self { value, label }
    }
}
#[cfg(feature = "calendar")]
impl Widget for DatePicker<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        ui.vertical(|ui| {
            let id = ui.label(Type::Label.text(self.label)).id;
            let salt = id.value().to_string();
            ui.add(
                egui_extras::DatePickerButton::new(self.value)
                    .id_salt(&salt)
                    .show_icon(false),
            )
            .labelled_by(id)
        })
        .inner
    }
}

/// A 24-hour editor for [hour, minute].
pub struct TimePicker<'a> {
    value: &'a mut [u8; 2],
    label: &'a str,
}
impl<'a> TimePicker<'a> {
    /// Bind hours and minutes.
    pub fn new(value: &'a mut [u8; 2], label: &'a str) -> Self {
        Self { value, label }
    }
}
impl Widget for TimePicker<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let old = *self.value;
        let mut r = ui
            .vertical(|ui| {
                ui.label(Type::Label.text(self.label));
                ui.horizontal(|ui| {
                    for (part, max, label) in [(0, 23, "Hour"), (1, 59, "Minute")] {
                        let name = ui.label(label);
                        ui.add(
                            egui::DragValue::new(&mut self.value[part])
                                .range(0..=max)
                                .custom_formatter(|v, _| format!("{v:02.0}")),
                        )
                        .labelled_by(name.id);
                    }
                });
            })
            .response;
        if old != *self.value {
            r.mark_changed();
        }
        r
    }
}
