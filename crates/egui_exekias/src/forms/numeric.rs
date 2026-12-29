use crate::{Theme, Type};
use egui::{DragValue, Response, Sense, Stroke, Ui, Widget, emath::Numeric, vec2};
use std::ops::RangeInclusive;

/// A bounded numeric editor with drag and keyboard entry.
pub struct NumberInput<'a, T> {
    value: &'a mut T,
    range: RangeInclusive<T>,
    label: &'a str,
    speed: f64,
}
impl<'a, T: Numeric> NumberInput<'a, T> {
    /// Bind an integer or floating-point value.
    pub fn new(value: &'a mut T, range: RangeInclusive<T>, label: &'a str) -> Self {
        Self {
            value,
            range,
            label,
            speed: 1.,
        }
    }
    /// Drag sensitivity in units per point.
    pub fn speed(mut self, speed: f64) -> Self {
        self.speed = speed;
        self
    }
}
impl<T: Numeric> Widget for NumberInput<'_, T> {
    fn ui(self, ui: &mut Ui) -> Response {
        ui.vertical(|ui| {
            let id = ui.label(Type::Label.text(self.label)).id;
            ui.add(
                DragValue::new(self.value)
                    .range(self.range)
                    .speed(self.speed),
            )
            .labelled_by(id)
        })
        .inner
    }
}

/// A native labeled slider supporting integer and floating-point values.
pub struct Slider<'a, T> {
    value: &'a mut T,
    range: RangeInclusive<T>,
    label: &'a str,
}
impl<'a, T: Numeric> Slider<'a, T> {
    /// Bind a value to an inclusive range.
    pub fn new(value: &'a mut T, range: RangeInclusive<T>) -> Self {
        Self {
            value,
            range,
            label: "",
        }
    }
    /// Label the slider.
    pub fn label(mut self, label: &'a str) -> Self {
        self.label = label;
        self
    }
}
impl<T: Numeric> Widget for Slider<'_, T> {
    fn ui(self, ui: &mut Ui) -> Response {
        ui.vertical(|ui| {
            let label = (!self.label.is_empty()).then(|| ui.label(Type::Label.text(self.label)));
            ui.spacing_mut().slider_width = (ui.available_width() - 68.).max(40.);
            let r = ui.add(egui::Slider::new(self.value, self.range));
            if let Some(label) = label {
                r.labelled_by(label.id)
            } else {
                r
            }
        })
        .inner
    }
}

/// A shared track with two handles and keyboard-editable endpoints.
pub struct RangeSlider<'a> {
    values: &'a mut [f32; 2],
    bounds: RangeInclusive<f32>,
    label: &'a str,
}
impl<'a> RangeSlider<'a> {
    /// Bind ordered endpoints to finite bounds.
    pub fn new(values: &'a mut [f32; 2], bounds: RangeInclusive<f32>) -> Self {
        Self {
            values,
            bounds,
            label: "Range",
        }
    }
    /// Name the range.
    pub fn label(mut self, label: &'a str) -> Self {
        self.label = label;
        self
    }
}
impl Widget for RangeSlider<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let (min, max) = self.bounds.into_inner();
        if !min.is_finite()
            || !max.is_finite()
            || min >= max
            || !self.values.iter().all(|v| v.is_finite())
        {
            return ui.weak("Invalid slider bounds");
        }
        let old = *self.values;
        let mut low = old[0].clamp(min, max);
        let mut high = old[1].clamp(low, max);
        let mut response = ui
            .vertical(|ui| {
                ui.label(Type::Label.text(self.label));
                let (rect, r) = ui.allocate_exact_size(
                    vec2(ui.available_width().max(24.), 26.),
                    Sense::click_and_drag(),
                );
                let track = rect.shrink2(vec2(9., 0.));
                let x = |v: f32| egui::remap_clamp(v, min..=max, track.x_range());
                let id = r.id.with("endpoint");
                if r.enabled()
                    && (r.dragged() || r.clicked() || r.drag_stopped())
                    && let Some(pos) = r.interact_pointer_pos()
                {
                    let at = |x| egui::remap_clamp(x, track.x_range(), min..=max);
                    let value = at(pos.x);
                    if r.drag_started() || r.clicked() {
                        let origin = ui.input(|i| i.pointer.press_origin()).unwrap_or(pos);
                        let start = at(origin.x);
                        let choose_low = if low == high {
                            value < high
                        } else {
                            (low - start).abs() <= (high - start).abs()
                        };
                        ui.ctx().data_mut(|d| d.insert_temp(id, choose_low));
                    }
                    let left = ui.ctx().data(|d| d.get_temp(id).unwrap_or(false));
                    if left {
                        low = value.min(high);
                    } else {
                        high = value.max(low);
                    }
                }
                let c = Theme::current(ui).colors;
                let p = ui.painter();
                let handles = [low, high].map(|v| egui::pos2(x(v), track.center().y));
                p.line_segment(
                    [track.left_center(), track.right_center()],
                    Stroke::new(4., c.border),
                );
                p.line_segment(handles, Stroke::new(4., c.primary));
                for center in handles {
                    p.circle_filled(center, 7., c.primary);
                    p.circle_stroke(center, 7., Stroke::new(1., c.focus));
                }
                ui.horizontal_wrapped(|ui| {
                    let a = ui.label("Min");
                    ui.add(
                        DragValue::new(&mut low)
                            .range(min..=high)
                            .speed((max - min) / 200.),
                    )
                    .labelled_by(a.id);
                    let b = ui.label("Max");
                    ui.add(
                        DragValue::new(&mut high)
                            .range(low..=max)
                            .speed((max - min) / 200.),
                    )
                    .labelled_by(b.id);
                });
            })
            .response;
        if ui.is_enabled() && old != [low, high] {
            *self.values = [low, high];
            response.mark_changed();
        }
        response
    }
}
