use crate::Theme;
use egui::{Frame, InnerResponse, Response, Stroke, Ui, Widget};
/// A bordered content surface.
#[derive(Default)]
pub struct Card {
    padding: Option<i8>,
}
impl Card {
    /// Use the current surface tokens.
    pub fn new() -> Self {
        Self::default()
    }
    /// Override the default inset.
    pub fn padding(mut self, padding: i8) -> Self {
        self.padding = Some(padding);
        self
    }
    /// Compose arbitrary child widgets.
    pub fn show<R>(self, ui: &mut Ui, contents: impl FnOnce(&mut Ui) -> R) -> InnerResponse<R> {
        let t = Theme::current(ui);
        Frame::new()
            .inner_margin(self.padding.unwrap_or((16. * t.density.scale()) as i8))
            .fill(t.colors.surface)
            .stroke(Stroke::new(1., t.colors.border))
            .corner_radius(t.radius.saturating_add(4))
            .show(ui, contents)
    }
}
/// Divider perpendicular to the current layout direction.
pub struct Separator;
impl Widget for Separator {
    fn ui(self, ui: &mut Ui) -> Response {
        egui::Separator::default().ui(ui)
    }
}
mod accordion;
mod flow;
mod panes;
pub use accordion::*;
pub use egui::{CollapsingHeader as Collapsible, Grid, Panel as ResizablePanel, ScrollArea};
pub use flow::*;
pub use panes::*;

#[cfg(feature = "docking")]
mod docking;
#[cfg(feature = "docking")]
pub use docking::*;
