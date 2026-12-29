use crate::{Button, IconButton, Size, Variant, icons::Lucide};
use egui::{Popup, Response, Role, Ui, Widget, WidgetInfo};

/// A persistent two-state action.
pub struct ToggleButton<'a> {
    selected: &'a mut bool,
    label: &'a str,
}
impl<'a> ToggleButton<'a> {
    /// Bind the pressed state.
    pub fn new(selected: &'a mut bool, label: &'a str) -> Self {
        Self { selected, label }
    }
}
impl Widget for ToggleButton<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let mut response = ui.add(
            egui::Button::selectable(*self.selected, self.label).min_size(egui::vec2(
                0.,
                Size::Medium.height(crate::Theme::current(ui)),
            )),
        );
        if response.clicked() {
            *self.selected = !*self.selected;
            response.mark_changed();
        }
        response.widget_info(|| {
            WidgetInfo::selected(Role::Button, ui.is_enabled(), *self.selected, self.label)
        });
        response
    }
}

/// A row of mutually exclusive actions indexed in display order.
pub struct ButtonGroup<'a> {
    selected: &'a mut usize,
    options: &'a [&'a str],
}
impl<'a> ButtonGroup<'a> {
    /// Bind the selected index. Unmatched indices leave the group unselected.
    pub fn new(selected: &'a mut usize, options: &'a [&'a str]) -> Self {
        Self { selected, options }
    }
}
impl Widget for ButtonGroup<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let before = *self.selected;
        let mut group = ui
            .horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = 3.;
                for (index, label) in self.options.iter().enumerate() {
                    if ui
                        .selectable_label(*self.selected == index, *label)
                        .clicked()
                    {
                        *self.selected = index;
                    }
                }
            })
            .response;
        if before != *self.selected {
            group.mark_changed();
        }
        group
    }
}

/// A primary action with a separate popup of alternatives.
pub struct SplitButton<'a> {
    label: &'a str,
    options: &'a [&'a str],
}
/// Outcome of a split button.
pub struct SplitResponse {
    /// The primary action, independent of opening the menu.
    pub primary: Response,
    /// Index of the alternative activated this frame.
    pub alternative: Option<usize>,
}
impl<'a> SplitButton<'a> {
    /// Provide the main action and alternate action names.
    pub fn new(label: &'a str, options: &'a [&'a str]) -> Self {
        Self { label, options }
    }
    /// Display both targets.
    pub fn show(self, ui: &mut Ui) -> SplitResponse {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 2.;
            let primary = ui.add(Button::new(self.label));
            let menu = ui.add_enabled(
                !self.options.is_empty(),
                IconButton::new(Lucide::ChevronDown, "More actions").variant(Variant::Primary),
            );
            let mut alternative = None;
            if menu.enabled() {
                Popup::menu(&menu).show(|ui| {
                    for (index, label) in self.options.iter().enumerate() {
                        if ui.button(*label).clicked() {
                            alternative = Some(index);
                            ui.close();
                        }
                    }
                });
            }
            SplitResponse {
                primary,
                alternative,
            }
        })
        .inner
    }
}
