use egui::{DragValue, Response, Ui, Widget};
use egui_exekias::{Theme, Type};

/// An expandable inspector section with application-defined property rows.
pub struct Inspector<'a> {
    title: &'a str,
}
impl<'a> Inspector<'a> {
    /// Give each section a distinct title within its UI scope.
    pub fn new(title: &'a str) -> Self {
        Self { title }
    }
    /// Show the supplied editors while the section is expanded.
    pub fn show<R>(
        self,
        ui: &mut Ui,
        contents: impl FnOnce(&mut Ui) -> R,
    ) -> egui::collapsing_header::CollapsingResponse<R> {
        egui::CollapsingHeader::new(Type::Button.text(self.title))
            .default_open(true)
            .show(ui, contents)
    }
}

/// A row of draggable numeric components.
pub struct VectorEdit<'a> {
    values: &'a mut [f32],
    speed: f32,
}
impl<'a> VectorEdit<'a> {
    /// Edit one or more components in place.
    pub fn new(values: &'a mut [f32]) -> Self {
        Self { values, speed: 0.1 }
    }
    /// Units per logical point of dragging.
    pub fn speed(mut self, speed: f32) -> Self {
        self.speed = speed;
        self
    }
}
impl Widget for VectorEdit<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let c = Theme::current(ui).colors;
        let mut changed = false;
        let mut response = ui
            .vertical(|ui| {
                let columns = ((ui.available_width() / 77.) as usize).clamp(1, 4);
                for (row, chunk) in self.values.chunks_mut(columns).enumerate() {
                    ui.columns(chunk.len(), |cells| {
                        for (i, (cell, value)) in cells.iter_mut().zip(chunk).enumerate() {
                            let index = row * columns + i;
                            let axis = ["X", "Y", "Z", "W"]
                                .get(index)
                                .map_or_else(|| (index + 1).to_string(), |s| s.to_string());
                            cell.horizontal(|ui| {
                                ui.colored_label(
                                    [c.destructive, c.success, c.info, c.focus][index % 4],
                                    &axis,
                                );
                                changed |= ui
                                    .add_sized(
                                        [ui.available_width().max(32.), 26.],
                                        DragValue::new(value).speed(self.speed),
                                    )
                                    .on_hover_text(axis)
                                    .changed();
                            });
                        }
                    });
                }
            })
            .response;
        if changed {
            response.mark_changed();
        }
        response
    }
}

/// Local translation, Euler angles in degrees and per-axis scale.
#[derive(Debug, Copy, Clone, PartialEq)]
pub struct Transform {
    /// Position in scene units.
    pub position: [f32; 3],
    /// Euler rotation in degrees.
    pub rotation: [f32; 3],
    /// Per-axis scale factors.
    pub scale: [f32; 3],
}
impl Default for Transform {
    fn default() -> Self {
        Self {
            position: [0.; 3],
            rotation: [0.; 3],
            scale: [1.; 3],
        }
    }
}
/// Editable transform with an identity reset.
pub struct TransformEdit<'a>(pub &'a mut Transform);
impl Widget for TransformEdit<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let before = *self.0;
        let mut response = ui
            .vertical(|ui| {
                ui.label("Position");
                ui.add(VectorEdit::new(&mut self.0.position));
                ui.label("Rotation (°)");
                ui.add(VectorEdit::new(&mut self.0.rotation).speed(1.));
                ui.label("Scale");
                ui.add(VectorEdit::new(&mut self.0.scale).speed(0.01));
                if ui.small_button("Reset transform").clicked() {
                    *self.0 = Transform::default();
                }
            })
            .response;
        if *self.0 != before {
            response.mark_changed();
        }
        response
    }
}
