use egui::{Response, Ui, Widget};

/// A tree entry with a stable key independent of its display label.
pub struct TreeNode<'a> {
    /// Unique key within the tree.
    pub key: usize,
    /// Display name.
    pub label: &'a str,
    /// A nonempty slice creates an expandable branch.
    pub children: &'a [TreeNode<'a>],
}
impl<'a> TreeNode<'a> {
    /// Create a selectable leaf.
    pub const fn leaf(key: usize, label: &'a str) -> Self {
        Self {
            key,
            label,
            children: &[],
        }
    }
    /// Create an expandable branch.
    pub const fn branch(key: usize, label: &'a str, children: &'a [TreeNode<'a>]) -> Self {
        Self {
            key,
            label,
            children,
        }
    }
}

/// A nested, single-selection tree with persistent expansion.
pub struct TreeView<'a> {
    selected: &'a mut Option<usize>,
    nodes: &'a [TreeNode<'a>],
}
impl<'a> TreeView<'a> {
    /// Bind a selected node key.
    pub fn new(selected: &'a mut Option<usize>, nodes: &'a [TreeNode<'a>]) -> Self {
        Self { selected, nodes }
    }
}
fn rows(ui: &mut Ui, selected: &mut Option<usize>, nodes: &[TreeNode<'_>]) {
    for node in nodes {
        let id = ui.make_persistent_id(node.key);
        let draw = |ui: &mut Ui| ui.selectable_value(selected, Some(node.key), node.label);
        if node.children.is_empty() {
            ui.push_id(node.key, draw);
        } else {
            egui::collapsing_header::CollapsingState::load_with_default_open(ui.ctx(), id, true)
                .show_header(ui, draw)
                .body(|ui| rows(ui, selected, node.children));
        }
    }
}
impl Widget for TreeView<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let before = *self.selected;
        let mut r = ui
            .vertical(|ui| rows(ui, self.selected, self.nodes))
            .response;
        if before != *self.selected {
            r.mark_changed();
        }
        r
    }
}
