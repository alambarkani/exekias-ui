mod commands;
mod destinations;
mod tree;
use crate::Theme;
pub use commands::*;
pub use destinations::*;
pub use egui::containers::menu::{MenuBar, MenuButton as DropdownMenu};
use egui::{Frame, InnerResponse, Popup, Response, Ui};
pub use tree::*;

/// A secondary-click menu bound to an existing target.
pub struct ContextMenu;
impl ContextMenu {
    /// Anchor a menu at the pointer after a secondary click.
    pub fn show<R>(
        target: &Response,
        contents: impl FnOnce(&mut Ui) -> R,
    ) -> Option<InnerResponse<R>> {
        if !target.enabled() {
            return None;
        }
        Popup::context_menu(target).show(contents)
    }
}

/// A wrapping horizontal group of related commands.
pub struct Toolbar;
impl Toolbar {
    /// Use the active theme for the toolbar background.
    pub fn show<R>(ui: &mut Ui, contents: impl FnOnce(&mut Ui) -> R) -> InnerResponse<R> {
        let t = Theme::current(ui);
        Frame::new()
            .inner_margin(6)
            .corner_radius(t.radius)
            .fill(t.colors.surface)
            .show(ui, |ui| ui.horizontal_wrapped(contents).inner)
    }
}
