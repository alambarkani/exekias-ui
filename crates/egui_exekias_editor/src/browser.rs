use egui::{Response, Ui, Widget};
use egui_exekias::{TreeNode, TreeView, icons::Lucide};

/// Hierarchy browser with stable keys and a flat search across descendants.
pub struct Hierarchy<'a> {
    /// Expanded view when the filter is empty.
    pub roots: &'a [TreeNode<'a>],
    /// Selected node key.
    pub selected: &'a mut Option<usize>,
    /// Case-insensitive substring query.
    pub filter: &'a mut String,
}
fn matches(
    ui: &mut Ui,
    nodes: &[TreeNode<'_>],
    selected: &mut Option<usize>,
    query: &str,
) -> usize {
    let mut found = 0;
    for node in nodes {
        if node.label.to_lowercase().contains(query) {
            ui.push_id(node.key, |ui| {
                ui.selectable_value(selected, Some(node.key), node.label)
            });
            found += 1;
        }
        found += matches(ui, node.children, selected, query);
    }
    found
}
impl Widget for Hierarchy<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let old = *self.selected;
        let mut r = ui
            .vertical(|ui| {
                ui.add(
                    egui::TextEdit::singleline(self.filter)
                        .hint_text("Find object")
                        .desired_width(f32::INFINITY),
                );
                let query = self.filter.trim().to_lowercase();
                if query.is_empty() {
                    ui.add(TreeView::new(self.selected, self.roots));
                } else if matches(ui, self.roots, self.selected, &query) == 0 {
                    ui.weak("No matching objects");
                }
            })
            .response;
        if old != *self.selected {
            r.mark_changed();
        }
        r
    }
}

/// Searchable asset tiles. Selection refers to the original item index.
pub struct AssetBrowser<'a> {
    /// Display label and thumbnail icon for each entry.
    pub assets: &'a [(&'a str, Lucide)],
    /// Selected entry.
    pub selected: &'a mut Option<usize>,
    /// Case-insensitive name filter.
    pub filter: &'a mut String,
}
impl Widget for AssetBrowser<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let old = *self.selected;
        let mut r = ui
            .vertical(|ui| {
                ui.add(
                    egui::TextEdit::singleline(self.filter)
                        .hint_text("Search assets")
                        .desired_width(f32::INFINITY),
                );
                let query = self.filter.trim().to_lowercase();
                let mut any = false;
                ui.horizontal_wrapped(|ui| {
                    for (i, &(label, icon)) in self.assets.iter().enumerate() {
                        if !label.to_lowercase().contains(&query) {
                            continue;
                        }
                        any = true;
                        let tile = egui::Button::image_and_text(icon.size(18.).image(), label)
                            .selected(*self.selected == Some(i))
                            .truncate();
                        if ui
                            .add_sized([125., 44.], tile)
                            .on_hover_text(label)
                            .clicked()
                        {
                            *self.selected = Some(i);
                        }
                    }
                });
                if !any {
                    ui.weak("No matching assets");
                }
            })
            .response;
        if old != *self.selected {
            r.mark_changed();
        }
        r
    }
}
