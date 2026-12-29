use egui::{Response, Ui, Widget};
use egui_exekias::{IconButton, Size, icons::Lucide};

/// A named layer keyed independently of its stacking position.
#[derive(Clone, Debug)]
pub struct Layer {
    /// Stable identifier.
    pub id: usize,
    /// Display name.
    pub name: String,
    /// Whether the scene should draw the layer.
    pub visible: bool,
    /// Whether the scene should prevent edits.
    pub locked: bool,
}
impl Layer {
    /// Create a visible, unlocked layer.
    pub fn new(id: usize, name: impl Into<String>) -> Self {
        Self {
            id,
            name: name.into(),
            visible: true,
            locked: false,
        }
    }
}
/// Front-to-back stack with visibility, lock and ordering controls.
pub struct LayerList<'a> {
    /// Frontmost layer first.
    pub layers: &'a mut [Layer],
    /// Selected layer ID.
    pub selected: &'a mut Option<usize>,
}
impl Widget for LayerList<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let mut changed = false;
        let mut reorder = None;
        let len = self.layers.len();
        let mut r = ui
            .vertical(|ui| {
                for (i, item) in self.layers.iter_mut().enumerate() {
                    ui.push_id(item.id, |ui| {
                        ui.horizontal(|ui| {
                            let button =
                                |icon, label| IconButton::new(icon, label).size(Size::ExtraSmall);
                            if ui
                                .add(button(
                                    if item.visible {
                                        Lucide::Eye
                                    } else {
                                        Lucide::EyeOff
                                    },
                                    "Toggle visibility",
                                ))
                                .clicked()
                            {
                                item.visible = !item.visible;
                                changed = true;
                            }
                            if ui
                                .add(button(
                                    if item.locked {
                                        Lucide::Lock
                                    } else {
                                        Lucide::LockOpen
                                    },
                                    "Toggle lock",
                                ))
                                .clicked()
                            {
                                item.locked = !item.locked;
                                changed = true;
                            }
                            let width = (ui.available_width() - 72.).max(32.);
                            if ui
                                .add_sized(
                                    [width, 26.],
                                    egui::Button::selectable(
                                        *self.selected == Some(item.id),
                                        &item.name,
                                    )
                                    .truncate(),
                                )
                                .clicked()
                            {
                                *self.selected = Some(item.id);
                                changed = true;
                            }
                            if ui
                                .add_enabled(i > 0, button(Lucide::ArrowUp, "Move forward"))
                                .clicked()
                            {
                                reorder = Some((i, i - 1));
                            }
                            if ui
                                .add_enabled(
                                    i + 1 < len,
                                    button(Lucide::ArrowDown, "Move backward"),
                                )
                                .clicked()
                            {
                                reorder = Some((i, i + 1));
                            }
                        })
                    });
                }
            })
            .response;
        if let Some((a, b)) = reorder {
            self.layers.swap(a, b);
            changed = true;
        }
        if changed {
            r.mark_changed();
        }
        r
    }
}
