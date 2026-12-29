use egui::{Align, Frame, InnerResponse, Layout, Response, Sense, Ui, Widget, vec2};

/// Padded content constrained to a maximum width.
#[derive(Default)]
pub struct Container {
    max_width: Option<f32>,
    padding: i8,
}
impl Container {
    /// Start without padding or a width limit.
    pub fn new() -> Self {
        Self::default()
    }
    /// Maximum inner width in points.
    pub fn max_width(mut self, width: f32) -> Self {
        self.max_width = Some(width.max(0.));
        self
    }
    /// Inner inset on all sides.
    pub fn padding(mut self, points: i8) -> Self {
        self.padding = points.max(0);
        self
    }
    /// Lay out children within the available width.
    pub fn show<R>(self, ui: &mut Ui, contents: impl FnOnce(&mut Ui) -> R) -> InnerResponse<R> {
        Frame::new().inner_margin(self.padding).show(ui, |ui| {
            ui.set_width(
                ui.available_width()
                    .min(self.max_width.unwrap_or(f32::INFINITY)),
            );
            contents(ui)
        })
    }
}

/// A row or column with consistent spacing.
pub struct Stack {
    horizontal: bool,
    gap: Option<f32>,
    wrap: bool,
}
impl Stack {
    /// Stack from top to bottom.
    pub fn vertical() -> Self {
        Self {
            horizontal: false,
            gap: None,
            wrap: false,
        }
    }
    /// Place children from left to right.
    pub fn horizontal() -> Self {
        Self {
            horizontal: true,
            ..Self::vertical()
        }
    }
    /// Wrap horizontal rows at the available width.
    pub fn wrap(mut self, wrap: bool) -> Self {
        self.wrap = wrap;
        self
    }
    /// Distance between neighboring children.
    pub fn gap(mut self, points: f32) -> Self {
        self.gap = Some(points.max(0.));
        self
    }
    /// Lay out arbitrary child widgets.
    pub fn show<R>(self, ui: &mut Ui, contents: impl FnOnce(&mut Ui) -> R) -> InnerResponse<R> {
        let draw = |ui: &mut Ui| {
            if let Some(gap) = self.gap {
                ui.spacing_mut().item_spacing = egui::Vec2::splat(gap);
            }
            contents(ui)
        };
        if self.horizontal {
            if self.wrap {
                ui.horizontal_wrapped(draw)
            } else {
                ui.horizontal(draw)
            }
        } else {
            ui.vertical(draw)
        }
    }
}

/// Distribute a row's available space across weighted columns.
pub struct Flex<'a> {
    weights: &'a [f32],
    gap: f32,
}
impl<'a> Flex<'a> {
    /// Each weight specifies a share of the row. Nonpositive weights receive zero width.
    pub fn new(weights: &'a [f32]) -> Self {
        Self { weights, gap: 8. }
    }
    /// Space between columns.
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap.max(0.);
        self
    }
    /// Draw each nonempty column once, passing its original index.
    pub fn show(self, ui: &mut Ui, mut column: impl FnMut(&mut Ui, usize)) -> Response {
        let active = |w: f32| w.is_finite() && w > 0.;
        let count = self.weights.iter().filter(|&&w| active(w)).count();
        let total: f64 = self
            .weights
            .iter()
            .filter(|&&w| active(w))
            .map(|&w| f64::from(w))
            .sum();
        let gaps = count.saturating_sub(1) as f32;
        let gap = self.gap.min(ui.available_width() / gaps.max(1.));
        let available = (ui.available_width() - gap * gaps).max(0.);
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for (index, &weight) in self.weights.iter().enumerate() {
                if active(weight) {
                    let width = available * (f64::from(weight) / total) as f32;
                    ui.allocate_ui_with_layout(
                        vec2(width, 0.),
                        Layout::top_down(Align::Min),
                        |ui| {
                            ui.set_width(width);
                            column(ui, index);
                        },
                    );
                }
            }
        })
        .response
    }
}

/// Empty space along the parent layout's main axis.
pub struct Spacer(pub f32);
impl Widget for Spacer {
    fn ui(self, ui: &mut Ui) -> Response {
        let length = self.0.max(0.);
        let size = if ui.layout().is_horizontal() {
            vec2(length, 0.)
        } else {
            vec2(0., length)
        };
        ui.allocate_response(size, Sense::hover())
    }
}
