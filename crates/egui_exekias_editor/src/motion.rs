use crate::canvas::{arrows, fraction, handle, panel};
use egui::{Align2, FontId, Pos2, Response, Shape, Stroke, Ui, Widget, pos2, vec2};
use egui_exekias::Theme;

/// Scrub a normalized playhead or move individual keyframes.
pub struct TimelineEditor<'a> {
    /// Current time as a fraction of the duration.
    pub time: &'a mut f32,
    /// Independent normalized keyframe positions. Order is preserved.
    pub keys: &'a mut [f32],
}
impl Widget for TimelineEditor<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let (rect, mut r) = panel(ui, 94.);
        let track = rect.shrink2(vec2(15., 8.));
        let c = Theme::current(ui).colors;
        let old = *self.time;
        if r.clicked() || r.drag_started() {
            r.request_focus();
        }
        if (r.clicked() || r.dragged())
            && let Some(p) = r.interact_pointer_pos()
        {
            *self.time = fraction(p, track).x;
        }
        let dx = arrows(&r).x;
        if dx != 0. {
            *self.time = (*self.time + dx * 0.01).clamp(0., 1.);
        }
        let x = |t: f32| track.left() + track.width() * t.clamp(0., 1.);
        for i in 0..=4 {
            let top = pos2(x(i as f32 / 4.), track.top());
            ui.painter().text(
                top,
                Align2::CENTER_TOP,
                format!("{}%", 25 * i),
                FontId::proportional(11.),
                c.secondary,
            );
            ui.painter().line_segment(
                [top + vec2(0., 20.), pos2(top.x, track.bottom())],
                Stroke::new(1., c.border),
            );
        }
        let y = track.center().y + 10.;
        ui.painter().line_segment(
            [pos2(track.left(), y), pos2(track.right(), y)],
            Stroke::new(2., c.muted),
        );
        for (i, t) in self.keys.iter_mut().enumerate() {
            let h = handle(ui, r.id.with(i), pos2(x(*t), y), "Move keyframe");
            let before = *t;
            if h.dragged()
                && let Some(p) = h.interact_pointer_pos()
            {
                *t = fraction(p, track).x;
            }
            if h.clicked() {
                *self.time = *t;
            }
            let dx = arrows(&h).x;
            if dx != 0. {
                *t = (*t + dx * 0.01).clamp(0., 1.);
            }
            if before != *t {
                r.mark_changed();
            }
        }
        let cursor = x(*self.time);
        ui.painter().line_segment(
            [
                pos2(cursor, track.top() + 18.),
                pos2(cursor, track.bottom()),
            ],
            Stroke::new(2., c.warning),
        );
        if old != *self.time {
            r.mark_changed();
        }
        r
    }
}

/// Normalized cubic Bézier controls with fixed endpoints (0,0) and (1,1).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Curve(pub [Pos2; 2]);
impl Default for Curve {
    fn default() -> Self {
        Self([pos2(0.35, 0.05), pos2(0.65, 0.95)])
    }
}
impl Curve {
    /// Point at a Bézier parameter in the unit interval.
    pub fn sample(&self, t: f32) -> Pos2 {
        let t = t.clamp(0., 1.);
        let u = 1. - t;
        (self.0[0].to_vec2() * (3. * u * u * t)
            + self.0[1].to_vec2() * (3. * u * t * t)
            + vec2(t * t * t, t * t * t))
        .to_pos2()
    }
}
/// Drag either tangent handle or focus it and use the arrow keys.
pub struct CurveEditor<'a>(pub &'a mut Curve);
impl Widget for CurveEditor<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let (rect, mut r) = panel(ui, 196.);
        let plot = rect.shrink(15.);
        let c = Theme::current(ui).colors;
        let screen = |p: Pos2| plot.min + plot.size() * vec2(p.x, 1. - p.y);
        for i in 0..=4 {
            let k = i as f32 / 4.;
            for line in [
                [screen(pos2(k, 0.)), screen(pos2(k, 1.))],
                [screen(pos2(0., k)), screen(pos2(1., k))],
            ] {
                ui.painter().line_segment(line, Stroke::new(1., c.border));
            }
        }
        for (i, p) in self.0.0.iter_mut().enumerate() {
            let start = if i == 0 {
                plot.left_bottom()
            } else {
                plot.right_top()
            };
            ui.painter()
                .line_segment([start, screen(*p)], Stroke::new(1., c.muted));
            let h = handle(ui, r.id.with(i), screen(*p), "Move tangent");
            let old = *p;
            if h.dragged()
                && let Some(cursor) = h.interact_pointer_pos()
            {
                let k = fraction(cursor, plot);
                *p = pos2(k.x, 1. - k.y);
            }
            let step = arrows(&h);
            if step != egui::Vec2::ZERO {
                *p = (*p + step * vec2(0.01, -0.01)).clamp(Pos2::ZERO, pos2(1., 1.));
            }
            if old != *p {
                r.mark_changed();
            }
        }
        let samples = (0..=80)
            .map(|i| screen(self.0.sample(i as f32 / 80.)))
            .collect();
        ui.painter()
            .add(Shape::line(samples, Stroke::new(2.5, c.focus)));
        r
    }
}
