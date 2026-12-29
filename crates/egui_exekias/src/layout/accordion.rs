use egui::{CollapsingHeader, Response, Ui};
/// A set of disclosures with at most one expanded section.
pub struct Accordion<'a> {
    expanded: &'a mut Option<usize>,
    titles: &'a [&'a str],
}
impl<'a> Accordion<'a> {
    /// Bind an optional open index to section titles.
    pub fn new(expanded: &'a mut Option<usize>, titles: &'a [&'a str]) -> Self {
        Self { expanded, titles }
    }
    /// Render each expanded section, including its closing animation.
    pub fn show(self, ui: &mut Ui, mut body: impl FnMut(&mut Ui, usize)) -> Response {
        let before = *self.expanded;
        let mut r = ui
            .vertical(|ui| {
                for (index, title) in self.titles.iter().enumerate() {
                    let expanded = before == Some(index);
                    let header = CollapsingHeader::new(*title)
                        .id_salt(index)
                        .open(Some(expanded))
                        .show(ui, |ui| body(ui, index));
                    if header.header_response.clicked() {
                        *self.expanded = if expanded { None } else { Some(index) };
                    }
                }
            })
            .response;
        if before != *self.expanded {
            r.mark_changed();
            ui.ctx().request_repaint();
        }
        r
    }
}
