use egui::{Color32, Mesh, Response, Sense, Shape, Ui, Widget, vec2};
/// Color at a normalized offset.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ColorStop {
    /// Position between 0 and 1.
    pub offset: f32,
    /// Color including alpha.
    pub color: Color32,
}
/// Ordered color stops with anchored endpoints.
#[derive(Clone, Debug, PartialEq)]
pub struct Gradient {
    stops: Vec<ColorStop>,
    selected: usize,
}
impl Gradient {
    /// Start with two colors.
    pub fn new(start: Color32, end: Color32) -> Self {
        Self {
            stops: vec![
                ColorStop {
                    offset: 0.,
                    color: start,
                },
                ColorStop {
                    offset: 1.,
                    color: end,
                },
            ],
            selected: 0,
        }
    }
    /// Stops ordered from left to right.
    pub fn stops(&self) -> &[ColorStop] {
        &self.stops
    }
    /// Interpolate in gamma space, clamping to the endpoint colors.
    pub fn sample(&self, t: f32) -> Color32 {
        for pair in self.stops.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            if t <= b.offset {
                return a.color.lerp_to_gamma(
                    b.color,
                    ((t - a.offset) / (b.offset - a.offset)).clamp(0., 1.),
                );
            }
        }
        self.stops.last().unwrap().color
    }
    /// Insert a new interior stop. Overlapping or out-of-range positions are rejected.
    pub fn insert(&mut self, offset: f32, color: Color32) -> bool {
        if !offset.is_finite()
            || !(0.0..=1.0).contains(&offset)
            || self.stops.iter().any(|s| (s.offset - offset).abs() < 0.01)
        {
            return false;
        }
        self.selected = self.stops.partition_point(|s| s.offset < offset);
        self.stops
            .insert(self.selected, ColorStop { offset, color });
        true
    }
}
/// Click the ramp to add a stop. Select a handle to edit its position and color.
pub struct GradientEditor<'a>(pub &'a mut Gradient);
impl Widget for GradientEditor<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let g = self.0;
        let mut changed = false;
        let mut response = ui
            .vertical(|ui| {
                let (rect, r) =
                    ui.allocate_exact_size(vec2(ui.available_width(), 48.), Sense::click());
                let x = |k: f32| rect.left() + rect.width() * k;
                let mut mesh = Mesh::default();
                for (i, stop) in g.stops.iter().enumerate() {
                    for y in [rect.top(), rect.bottom()] {
                        mesh.colored_vertex(egui::pos2(x(stop.offset), y), stop.color);
                    }
                    if i > 0 {
                        let b = 2 * i as u32;
                        mesh.add_triangle(b - 2, b - 1, b);
                        mesh.add_triangle(b, b - 1, b + 1);
                    }
                }
                ui.painter().add(Shape::mesh(mesh));
                if r.clicked()
                    && let Some(p) = r.interact_pointer_pos()
                {
                    let t = crate::canvas::fraction(p, rect).x;
                    changed |= g.insert(t, g.sample(t));
                }
                ui.allocate_space(vec2(rect.width(), 18.));
                for (i, stop) in g.stops.iter().enumerate() {
                    let p = egui::pos2(
                        x(stop.offset).clamp(rect.left(), rect.right()),
                        rect.bottom() + 12.,
                    );
                    let h = crate::canvas::handle(ui, r.id.with(i), p, "Select stop");
                    ui.painter().circle_filled(
                        p,
                        if i == g.selected { 6. } else { 4. },
                        stop.color,
                    );
                    if i == g.selected {
                        ui.painter()
                            .circle_stroke(p, 7., (1., ui.visuals().text_color()));
                    }
                    if h.clicked() {
                        g.selected = i;
                    }
                }
                ui.horizontal_wrapped(|ui| {
                    let i = g.selected;
                    changed |= ui.color_edit_button_srgba(&mut g.stops[i].color).changed();
                    if i > 0 && i + 1 < g.stops.len() {
                        let range = g.stops[i - 1].offset + 0.005..=g.stops[i + 1].offset - 0.005;
                        changed |= ui
                            .add(egui::Slider::new(&mut g.stops[i].offset, range).text("Position"))
                            .changed();
                        if ui.button("Remove").clicked() {
                            g.stops.remove(i);
                            g.selected -= 1;
                            changed = true;
                        }
                    } else {
                        ui.weak("Click the ramp to add a stop");
                    }
                });
            })
            .response;
        if changed {
            response.mark_changed();
        }
        response
    }
}
