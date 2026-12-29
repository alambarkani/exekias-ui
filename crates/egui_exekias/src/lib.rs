//! Exekias UI, composable egui controls.
//! ```
//! use egui_exekias::prelude::*;
//! egui::__run_test_ui(|ui| {
//!     ui.add(Button::new("Save").icon(icons::SAVE));
//! });
//! ```
mod actions;
mod button;
mod data;
mod feedback;
mod forms;
mod input;
mod layout;
mod navigation;
mod overlays;
mod toggle;
mod utilities;

pub use actions::*;
pub use button::*;
pub use data::*;
#[cfg(feature = "charts")]
pub use egui_exekias_charts as charts;
pub use egui_exekias_core::*;
pub use egui_exekias_icons as icons;
pub use feedback::*;
pub use forms::*;
pub use icons::LucideIcon as Icon;
pub use input::*;
pub use layout::*;
pub use navigation::*;
pub use overlays::*;
pub use toggle::*;
pub use utilities::*;

/// Install fonts, SVG support and a theme during app creation.
pub fn install(ctx: &egui::Context, theme: Theme) {
    #[cfg(feature = "fonts")]
    install_fonts(ctx);
    icons::install(ctx);
    theme.apply(ctx);
}

/// Common controls and extension traits.
pub mod prelude {
    #[cfg(feature = "charts")]
    pub use crate::charts::*;
    pub use crate::{
        Button, ButtonExt, Checkbox, Density, Icon, IconButton, Scheme, Size, Switch, TextInput,
        Theme, ThemeExt, Type, Variant, icons,
    };
    pub use crate::{
        actions::*, data::*, feedback::*, forms::*, layout::*, navigation::*, overlays::*,
        utilities::*,
    };
}
fn focus(ui: &egui::Ui, response: &egui::Response, rect: egui::Rect, radius: u8, theme: Theme) {
    if response.has_focus() {
        ui.painter().rect_stroke(
            rect.expand(3.),
            radius.saturating_add(2),
            egui::Stroke::new(2., theme.colors.focus),
            egui::StrokeKind::Outside,
        );
    }
}
#[cfg(test)]
mod interaction_tests;
#[cfg(test)]
mod structure_tests;
#[cfg(test)]
mod tests;
