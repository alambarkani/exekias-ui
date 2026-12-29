//! Scalable Lucide icons for Exekias.
pub use egui_lucide::{Lucide, LucideIcon};
/// Enable inline SVG rendering.
pub fn install(ctx: &egui::Context) {
    egui_extras::install_image_loaders(ctx);
}
/// Save action.
pub const SAVE: Lucide = Lucide::Save;
/// Preferences.
pub const SETTINGS: Lucide = Lucide::Settings;
