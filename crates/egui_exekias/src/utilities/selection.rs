use std::collections::BTreeSet;

/// How a selection gesture affects prior selections.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SelectionMode {
    /// Select only the target.
    Replace,
    /// Toggle the target independently.
    Toggle,
    /// Extend from the anchor through the current visible order.
    Range,
}
impl SelectionMode {
    /// Interpret Shift as a range and Ctrl/Cmd as a toggle.
    pub fn from_modifiers(modifiers: egui::Modifiers) -> Self {
        if modifiers.shift {
            Self::Range
        } else if modifiers.command {
            Self::Toggle
        } else {
            Self::Replace
        }
    }
}

/// Multi-selection keyed by stable IDs. Filtering alone preserves hidden items.
#[derive(Clone, Debug)]
pub struct Selection<K> {
    items: BTreeSet<K>,
    anchor: Option<K>,
    cursor: Option<K>,
}
impl<K> Default for Selection<K> {
    fn default() -> Self {
        Self {
            items: BTreeSet::new(),
            anchor: None,
            cursor: None,
        }
    }
}
impl<K: Ord + Clone> Selection<K> {
    /// Selected keys in key order.
    pub fn items(&self) -> &BTreeSet<K> {
        &self.items
    }
    /// Most recent selected key or the first remaining selection after a toggle.
    pub fn primary(&self) -> Option<&K> {
        self.cursor
            .as_ref()
            .filter(|id| self.items.contains(*id))
            .or_else(|| self.items.first())
    }
    /// Cursor in the supplied view, even if the cursor was toggled off.
    pub fn cursor_position(&self, visible: &[K]) -> Option<usize> {
        self.cursor
            .as_ref()
            .and_then(|id| visible.iter().position(|key| key == id))
    }
    /// Discard selection and anchor.
    pub fn clear(&mut self) {
        self.items.clear();
        self.anchor = None;
        self.cursor = None;
    }
    /// Forget deleted IDs. Pass the full set of valid keys, including hidden ones.
    pub fn retain(&mut self, valid: impl Fn(&K) -> bool) {
        self.items.retain(&valid);
        if self.anchor.as_ref().is_some_and(|k| !valid(k)) {
            self.anchor = None;
        }
        if self.cursor.as_ref().is_some_and(|k| !valid(k)) {
            self.cursor = None;
        }
    }
    /// Apply a gesture at a visible index. Returns false for invalid positions.
    pub fn select(&mut self, visible: &[K], position: usize, mode: SelectionMode) -> bool {
        let Some(key) = visible.get(position) else {
            return false;
        };
        self.cursor = Some(key.clone());
        if mode == SelectionMode::Range
            && let Some(start) = self
                .anchor
                .as_ref()
                .and_then(|a| visible.iter().position(|k| k == a))
        {
            self.items.clear();
            self.items.extend(
                visible[start.min(position)..=start.max(position)]
                    .iter()
                    .cloned(),
            );
            return true;
        }
        self.anchor = Some(key.clone());
        if mode != SelectionMode::Toggle {
            self.items.clear();
        }
        if !self.items.insert(key.clone()) {
            self.items.remove(key);
        }
        true
    }
}
