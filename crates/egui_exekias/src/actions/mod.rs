mod copy;
mod floating;
mod group;
pub use copy::*;
pub use floating::*;
pub use group::*;

use egui::{Response, Ui, Widget};

/// An external hyperlink. The host integration handles opening the URL.
pub struct Link<'a> {
    label: &'a str,
    url: &'a str,
}
impl<'a> Link<'a> {
    /// Use a descriptive label and destination.
    pub fn new(label: &'a str, url: &'a str) -> Self {
        Self { label, url }
    }
}
impl Widget for Link<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        ui.hyperlink_to(self.label, self.url)
    }
}
