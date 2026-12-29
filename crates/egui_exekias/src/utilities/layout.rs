use crate::{
    DockState,
    dock::{Node, Surface},
};
use std::collections::BTreeSet;

/// Serializable dock arrangement for a particular workspace and schema version.
/// Store stable panel names separately from document content.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SavedLayout {
    workspace: String,
    version: u32,
    state: DockState<String>,
}
impl SavedLayout {
    /// Capture a layout at save time. The application chooses the storage backend.
    pub fn capture(workspace: &str, version: u32, layout: &DockState<String>) -> Self {
        Self {
            workspace: workspace.to_owned(),
            version,
            state: layout.clone(),
        }
    }
    /// Restore a compatible snapshot, preserving intentionally closed tabs.
    /// Fall back to the default layout on a version mismatch, unknown or duplicate panels,
    /// or an empty workspace.
    pub fn restore(
        self,
        workspace: &str,
        version: u32,
        default: DockState<String>,
    ) -> DockState<String> {
        let known: BTreeSet<_> = default
            .iter_all_tabs()
            .map(|(_, tab)| tab.as_str())
            .collect();
        let mut seen = BTreeSet::new();
        let compatible = self.workspace == workspace
            && self.version == version
            && matches!(self.state.iter_surfaces().next(), Some(Surface::Main(_)))
            && self.state.iter_all_nodes().all(|(_, node)| match node {
                Node::Leaf(leaf) => {
                    leaf.active.0 < leaf.tabs.len()
                        && leaf
                            .tabs
                            .iter()
                            .all(|id| known.contains(id.as_str()) && seen.insert(id))
                }
                Node::Horizontal(split) | Node::Vertical(split) => {
                    (0.0..=1.0).contains(&split.fraction)
                }
                Node::Empty => true,
            });
        if compatible && !seen.is_empty() {
            self.state
        } else {
            default
        }
    }
}
