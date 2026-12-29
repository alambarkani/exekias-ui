use crate::{Button, Size, icons::Lucide};
use egui::{Align2, Area, Context, Id, Order, Response, Ui, Widget, vec2};

/// A prominent action usable inline or anchored above the viewport.
pub struct FloatingActionButton<'a> {
    icon: Lucide,
    label: &'a str,
}
impl<'a> FloatingActionButton<'a> {
    /// Choose an icon and short visible label.
    pub fn new(icon: Lucide, label: &'a str) -> Self {
        Self { icon, label }
    }
    /// Float in the lower right with a stable caller-supplied ID.
    pub fn show(self, ctx: &Context, id: Id) -> Response {
        Area::new(id)
            .order(Order::Foreground)
            .anchor(Align2::RIGHT_BOTTOM, vec2(-24., -24.))
            .show(ctx, |ui| ui.add(self))
            .inner
    }
}
impl Widget for FloatingActionButton<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        ui.add(
            Button::new(self.label)
                .icon(self.icon)
                .size(Size::Large)
                .radius(32),
        )
    }
}
