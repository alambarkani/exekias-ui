use crate::{Size, Theme, focus, motion};
use egui::{
    Align2, FontId, Rect, Response, Role, Sense, Stroke, StrokeKind, Ui, Widget, WidgetInfo, vec2,
};

/// Binary preference with a sliding thumb.
#[must_use]
pub struct Switch<'a> {
    value: &'a mut bool,
    label: &'a str,
    size: Size,
}
impl<'a> Switch<'a> {
    /// Bind a boolean.
    pub fn new(value: &'a mut bool) -> Self {
        Self {
            value,
            label: "",
            size: Size::Medium,
        }
    }
    /// Visible and accessible name.
    pub fn label(mut self, label: &'a str) -> Self {
        self.label = label;
        self
    }
    /// Control height.
    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }
    fn show(self, ui: &mut Ui, switch: bool) -> Response {
        let theme = Theme::current(ui);
        let c = theme.colors;
        let height = self.size.height(theme);
        let h = (height * 0.56).round();
        let w = if switch { h * 1.8 } else { h };
        let font = FontId::proportional(14.);
        let label_width = if self.label.is_empty() {
            0.
        } else {
            ui.painter()
                .layout_no_wrap(self.label.into(), font.clone(), c.text)
                .size()
                .x
                + 10.
        };
        let (rect, mut r) = ui.allocate_exact_size(vec2(w + label_width, height), Sense::click());
        if r.clicked() {
            *self.value = !*self.value;
            r.mark_changed();
        }
        r.widget_info(|| {
            WidgetInfo::selected(
                if switch { Role::Switch } else { Role::CheckBox },
                ui.is_enabled(),
                *self.value,
                self.label,
            )
        });
        let t = motion::transition(ui.ctx(), r.id, *self.value, 0.18, theme.reduced_motion);
        let track = Rect::from_center_size(rect.left_center() + vec2(w * 0.5, 0.), vec2(w, h));
        let radius = if switch { h as u8 } else { 4 };
        let bg = if r.hovered() { c.hover } else { c.elevated };
        let p = ui.painter();
        p.rect(
            track,
            radius,
            bg.lerp_to_gamma(c.primary, t),
            Stroke::new(1., c.secondary.lerp_to_gamma(c.primary, t)),
            StrokeKind::Inside,
        );
        focus(ui, &r, track, radius, theme);
        if switch {
            let position = if *self.value {
                motion::spring(t)
            } else {
                1. - motion::spring(1. - t)
            };
            p.circle_filled(
                track.left_center() + vec2(h * 0.5 + (w - h) * position, 0.),
                h * 0.5 - 3.,
                c.secondary.lerp_to_gamma(egui::Color32::WHITE, t),
            );
        } else if t > 0. {
            let center = track.center();
            p.add(egui::Shape::line(
                vec![
                    center + vec2(-0.24, 0.) * h * t,
                    center + vec2(-0.06, 0.17) * h * t,
                    center + vec2(0.26, -0.19) * h * t,
                ],
                Stroke::new(2., egui::Color32::WHITE),
            ));
        }
        if !self.label.is_empty() {
            p.text(
                track.right_center() + vec2(10., 0.),
                Align2::LEFT_CENTER,
                self.label,
                font,
                c.text,
            );
        }
        r
    }
}
impl Widget for Switch<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        self.show(ui, true)
    }
}
/// A checkbox bound to caller state.
#[must_use]
pub struct Checkbox<'a>(Switch<'a>);
impl<'a> Checkbox<'a> {
    /// Bind a boolean and a descriptive label.
    pub fn new(value: &'a mut bool, label: &'a str) -> Self {
        Self(Switch::new(value).label(label))
    }
    /// Control height.
    pub fn size(mut self, size: Size) -> Self {
        self.0 = self.0.size(size);
        self
    }
}
impl Widget for Checkbox<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        self.0.show(ui, false)
    }
}
