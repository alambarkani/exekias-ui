use std::collections::VecDeque;

/// Bounded undo and redo for owned snapshots. Keep one instance per document.
#[derive(Clone, Debug)]
pub struct History<T> {
    value: T,
    past: VecDeque<T>,
    future: Vec<T>,
    capacity: usize,
}
impl<T> History<T> {
    /// Retain up to `capacity` prior values. Zero disables undo.
    pub fn new(value: T, capacity: usize) -> Self {
        Self {
            value,
            past: VecDeque::new(),
            future: Vec::new(),
            capacity,
        }
    }
    /// Current committed state.
    pub fn current(&self) -> &T {
        &self.value
    }
    /// Whether undo can restore a previous value.
    pub fn can_undo(&self) -> bool {
        !self.past.is_empty()
    }
    /// Whether redo can restore a reverted change.
    pub fn can_redo(&self) -> bool {
        !self.future.is_empty()
    }
    /// Restore one prior value.
    pub fn undo(&mut self) -> bool {
        let Some(value) = self.past.pop_back() else {
            return false;
        };
        self.future.push(std::mem::replace(&mut self.value, value));
        true
    }
    /// Replay one undone edit.
    pub fn redo(&mut self) -> bool {
        let Some(value) = self.future.pop() else {
            return false;
        };
        self.past
            .push_back(std::mem::replace(&mut self.value, value));
        true
    }
    /// Start a new document without carrying over history.
    pub fn reset(&mut self, value: T) {
        self.value = value;
        self.past.clear();
        self.future.clear();
    }
}
impl<T: PartialEq> History<T> {
    /// Commit a distinct state and discard the redo branch. No-ops preserve redo.
    pub fn commit(&mut self, next: T) -> bool {
        if next == self.value {
            return false;
        }
        let old = std::mem::replace(&mut self.value, next);
        self.future.clear();
        if self.capacity > 0 {
            if self.past.len() == self.capacity {
                self.past.pop_front();
            }
            self.past.push_back(old);
        }
        true
    }
}
impl<T: Clone + PartialEq> History<T> {
    /// Apply several changes as a single undoable edit. Call once per action.
    pub fn edit(&mut self, change: impl FnOnce(&mut T)) -> bool {
        let mut next = self.value.clone();
        change(&mut next);
        self.commit(next)
    }
}
