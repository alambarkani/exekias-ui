use crate::Theme;
use egui::{
    Align2, Color32, FontId, Response, Role, Sense, Stroke, Ui, Vec2, Widget, WidgetInfo, vec2,
};

/// A determinate progress ring with a text percentage.
pub struct CircularProgress {
    fraction: f32,
    size: f32,
}
impl CircularProgress {
    /// Set progress between zero and one.
    pub fn new(fraction: f32) -> Self {
        Self {
            fraction: if fraction.is_finite() {
                fraction.clamp(0., 1.)
            } else {
                0.
            },
            size: 76.,
        }
    }
    /// Set diameter in points, at least 44.
    pub fn size(mut self, size: f32) -> Self {
        self.size = size.max(44.);
        self
    }
}
impl Widget for CircularProgress {
    fn ui(self, ui: &mut Ui) -> Response {
        let (rect, r) = ui.allocate_exact_size(Vec2::splat(self.size), Sense::hover());
        let c = Theme::current(ui).colors;
        let label = format!("{:.0}%", self.fraction * 100.);
        r.widget_info(|| WidgetInfo::labeled(Role::ProgressIndicator, ui.is_enabled(), &label));
        let radius = self.size * 0.5 - 3.;
        ui.painter()
            .circle_stroke(rect.center(), radius, Stroke::new(5., c.border));
        if self.fraction > 0. {
            let steps = (self.fraction * 96.).ceil() as usize;
            let path = (0..=steps)
                .map(|i| {
                    rect.center()
                        + Vec2::angled(
                            std::f32::consts::TAU
                                * (self.fraction * i as f32 / steps as f32 - 0.25),
                        ) * radius
                })
                .collect();
            ui.painter()
                .add(egui::Shape::line(path, Stroke::new(5., c.primary)));
        }
        ui.painter().text(
            rect.center(),
            Align2::CENTER_CENTER,
            label,
            FontId::proportional((self.size * 0.2).clamp(11., 18.)),
            c.text,
        );
        r
    }
}

/// Indeterminate activity with a static alternative for reduced motion.
pub struct Spinner;
impl Widget for Spinner {
    fn ui(self, ui: &mut Ui) -> Response {
        let t = Theme::current(ui);
        let (rect, r) = ui.allocate_exact_size(Vec2::splat(24.), Sense::hover());
        r.widget_info(|| WidgetInfo::labeled(Role::ProgressIndicator, true, "Loading"));
        paint_spinner(ui, rect, t);
        r
    }
}
fn paint_spinner(ui: &Ui, rect: egui::Rect, t: Theme) {
    if t.reduced_motion {
        ui.painter()
            .circle_stroke(rect.center(), 9., Stroke::new(3., t.colors.focus));
    } else {
        egui::Spinner::new()
            .color(t.colors.focus)
            .paint_at(ui, rect);
    }
}

/// A placeholder for pending content.
pub struct Skeleton {
    width: f32,
    height: f32,
}
impl Skeleton {
    /// Specify placeholder bounds in points.
    pub fn new(width: f32, height: f32) -> Self {
        Self { width, height }
    }
}
impl Widget for Skeleton {
    fn ui(self, ui: &mut Ui) -> Response {
        let (rect, r) = ui.allocate_exact_size(
            vec2(
                self.width.max(0.).min(ui.available_width()),
                self.height.max(0.),
            ),
            Sense::hover(),
        );
        if ui.is_rect_visible(rect) {
            let t = Theme::current(ui);
            let blend = if t.reduced_motion {
                0.5
            } else {
                ui.ctx().request_repaint();
                0.5 + 0.5 * ui.input(|i| (i.time * 3.).sin() as f32)
            };
            ui.painter().rect_filled(
                rect,
                t.radius,
                t.colors.elevated.lerp_to_gamma(t.colors.border, blend),
            );
        }
        r
    }
}

/// Disable controls and shade their occupied region while a task is running.
pub struct LoadingOverlay(pub bool);
impl LoadingOverlay {
    /// The body still executes each frame so its layout remains stable.
    pub fn show<R>(
        self,
        ui: &mut Ui,
        contents: impl FnOnce(&mut Ui) -> R,
    ) -> egui::InnerResponse<R> {
        let body = ui.add_enabled_ui(!self.0, contents);
        if self.0 {
            let t = Theme::current(ui);
            let bounds = body.response.rect;
            let painter = ui.painter_at(bounds);
            painter.rect_filled(bounds, t.radius, Color32::from_black_alpha(130));
            paint_spinner(
                ui,
                egui::Rect::from_center_size(bounds.center(), Vec2::splat(24.)),
                t,
            );
        }
        body
    }
}
