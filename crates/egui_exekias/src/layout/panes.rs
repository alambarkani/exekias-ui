use crate::Theme;
use egui::{
    Align, CursorIcon, Key, Layout, Modifiers, Rect, Response, Role, Sense, Stroke, Ui, UiBuilder,
    WidgetInfo, vec2,
};

fn pane<R>(ui: &mut Ui, rect: Rect, contents: impl FnOnce(&mut Ui) -> R) -> R {
    let mut child = ui.new_child(
        UiBuilder::new()
            .max_rect(rect)
            .layout(Layout::top_down(Align::Min)),
    );
    child.shrink_clip_rect(rect);
    contents(&mut child)
}

/// A clipped region with a fixed width-to-height ratio.
pub struct AspectRatio(f32);
impl AspectRatio {
    /// Invalid ratios fall back to a square.
    pub fn new(ratio: f32) -> Self {
        Self(if ratio.is_finite() && ratio > 0. {
            ratio
        } else {
            1.
        })
    }
    /// Use the available width and give the closure the matching rectangle.
    pub fn show<R>(self, ui: &mut Ui, contents: impl FnOnce(&mut Ui) -> R) -> R {
        let width = ui.available_width();
        let (rect, _) = ui.allocate_exact_size(vec2(width, width / self.0), Sense::hover());
        pane(ui, rect, contents)
    }
}

/// Two clipped panes with a keyboard and pointer controlled divider.
pub struct SplitView<'a> {
    fraction: &'a mut f32,
    height: f32,
    vertical: bool,
}
impl<'a> SplitView<'a> {
    /// Fraction allocated to the left or top child, constrained to 10–90 percent.
    pub fn new(fraction: &'a mut f32) -> Self {
        Self {
            fraction,
            height: 160.,
            vertical: false,
        }
    }
    /// Stack the two panes vertically.
    pub fn vertical(mut self) -> Self {
        self.vertical = true;
        self
    }
    /// Total height of both panes in points.
    pub fn height(mut self, height: f32) -> Self {
        self.height = height.max(16.);
        self
    }
    /// Drag, double-click to reset, or focus the divider and use arrow keys.
    pub fn show(
        self,
        ui: &mut Ui,
        first: impl FnOnce(&mut Ui),
        second: impl FnOnce(&mut Ui),
    ) -> Response {
        let (bounds, _) =
            ui.allocate_exact_size(vec2(ui.available_width(), self.height), Sense::hover());
        let axis = usize::from(self.vertical);
        let span = bounds.size()[axis];
        let mut fraction = if self.fraction.is_finite() {
            self.fraction.clamp(0.1, 0.9)
        } else {
            0.5
        };
        let mut handle = bounds;
        let center = bounds.min[axis] + span * fraction;
        handle.min[axis] = center - 4.;
        handle.max[axis] = center + 4.;
        let mut r = ui
            .interact(
                handle,
                ui.next_auto_id().with("divider"),
                Sense::click_and_drag(),
            )
            .on_hover_and_drag_cursor(if self.vertical {
                CursorIcon::ResizeVertical
            } else {
                CursorIcon::ResizeHorizontal
            });
        r.widget_info(|| WidgetInfo::labeled(Role::Splitter, ui.is_enabled(), "Resize panes"));
        if r.double_clicked() {
            fraction = 0.5;
        } else if r.dragged()
            && let Some(pos) = r.interact_pointer_pos()
        {
            fraction = (pos[axis] - bounds.min[axis]) / span.max(1.);
        }
        if r.has_focus() {
            let (decrease, increase) = if self.vertical {
                (Key::ArrowUp, Key::ArrowDown)
            } else {
                (Key::ArrowLeft, Key::ArrowRight)
            };
            ui.input_mut(|i| {
                if i.consume_key(Modifiers::NONE, decrease) {
                    fraction -= 0.05;
                }
                if i.consume_key(Modifiers::NONE, increase) {
                    fraction += 0.05;
                }
            });
        }
        fraction = fraction.clamp(0.1, 0.9);
        if r.enabled() && fraction != *self.fraction {
            *self.fraction = fraction;
            r.mark_changed();
        }
        let center = bounds.min[axis] + span * fraction;
        let mut a = bounds;
        let mut b = bounds;
        a.max[axis] = (center - 6.).max(bounds.min[axis]);
        b.min[axis] = (center + 6.).min(bounds.max[axis]);
        pane(ui, a, first);
        pane(ui, b, second);
        let mut line = [bounds.min, bounds.max];
        for point in &mut line {
            point[axis] = center;
        }
        let colors = Theme::current(ui).colors;
        let active = r.hovered() || r.has_focus() || r.dragged();
        ui.painter().line_segment(
            line,
            Stroke::new(
                if active { 3. } else { 2. },
                if active { colors.focus } else { colors.border },
            ),
        );
        r
    }
}
