use egui::{Response, Ui, Widget};
pub use egui_commonmark::CommonMarkCache as MarkdownCache;

/// Render CommonMark with the host's active egui style and registered image loaders.
pub struct MarkdownViewer<'a> {
    cache: &'a mut MarkdownCache,
    text: &'a str,
}
impl<'a> MarkdownViewer<'a> {
    /// Keep the cache in application state between frames.
    pub fn new(cache: &'a mut MarkdownCache, text: &'a str) -> Self {
        Self { cache, text }
    }
}
impl Widget for MarkdownViewer<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let id = ui.next_auto_id();
        egui_commonmark::CommonMarkViewer::new()
            .explicit_image_uri_scheme(true)
            .show_with_id(id, ui, self.cache, self.text)
            .response
    }
}
