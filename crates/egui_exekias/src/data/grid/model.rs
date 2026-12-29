use crate::{Selection, SelectionMode};
use std::{
    cmp::Ordering,
    collections::{BTreeMap, BTreeSet},
};

/// Direction of the current column sort.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortDirection {
    /// Smaller values first.
    Ascending,
    /// Larger values first.
    Descending,
}

struct Row {
    cells: Vec<String>,
    folded: Vec<String>,
}
impl Row {
    fn new(cells: impl IntoIterator<Item = impl Into<String>>, columns: usize) -> Self {
        let mut cells: Vec<_> = cells.into_iter().take(columns).map(Into::into).collect();
        cells.resize_with(columns, String::new);
        let folded = cells.iter().map(|s| s.to_lowercase()).collect();
        Self { cells, folded }
    }
}

/// Owned grid data. Source indices stay fixed when filtering or sorting.
/// Store this in app state so idle frames only visit the viewport.
#[derive(Default)]
pub struct GridModel {
    headers: Vec<String>,
    rows: Vec<Row>,
    numeric: BTreeSet<usize>,
    numeric_values: BTreeMap<usize, Vec<Option<f64>>>,
    order: Vec<usize>,
    visible: Vec<usize>,
    sort: Option<(usize, SortDirection)>,
    filter: String,
    selection: Selection<usize>,
    pub(super) reset_scroll: bool,
}

impl GridModel {
    /// Column labels define the row width. Short rows are padded and excess cells are ignored.
    pub fn new(
        headers: impl IntoIterator<Item = impl Into<String>>,
        rows: impl IntoIterator<Item = impl IntoIterator<Item = impl Into<String>>>,
    ) -> Self {
        let mut model = Self {
            headers: headers.into_iter().map(Into::into).collect(),
            ..Default::default()
        };
        model.replace_rows(rows);
        model
    }
    /// Compare finite numeric strings by value in this column.
    pub fn numeric_column(mut self, index: usize) -> Self {
        if index < self.headers.len()
            && self.numeric.insert(index)
            && self.sort.is_some_and(|(i, _)| i == index)
        {
            self.reorder();
        }
        self
    }
    /// Replace source rows, keeping the query and ordering but clearing index-based selection.
    pub fn replace_rows(
        &mut self,
        rows: impl IntoIterator<Item = impl IntoIterator<Item = impl Into<String>>>,
    ) {
        self.rows = rows
            .into_iter()
            .map(|row| Row::new(row, self.headers.len()))
            .collect();
        self.numeric_values.clear();
        self.clear_selection();
        self.reorder();
    }
    /// Display labels in column order.
    pub fn headers(&self) -> &[String] {
        &self.headers
    }
    /// Number of unfiltered rows.
    pub fn len(&self) -> usize {
        self.rows.len()
    }
    /// True when the source contains no rows.
    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }
    /// Access cells by original source index.
    pub fn row(&self, index: usize) -> Option<&[String]> {
        self.rows.get(index).map(|row| row.cells.as_slice())
    }
    /// Source indices in current display order.
    pub fn visible(&self) -> &[usize] {
        &self.visible
    }
    /// Current filter text.
    pub fn filter(&self) -> &str {
        &self.filter
    }
    /// Case-insensitive substring match across all columns.
    pub fn set_filter(&mut self, text: &str) {
        if self.filter != text {
            self.filter.clear();
            self.filter.push_str(text);
            self.refilter();
        }
    }
    /// Sorted column index and direction, or source order.
    pub fn sort(&self) -> Option<(usize, SortDirection)> {
        self.sort
    }
    /// Apply a column sort. Invalid columns return to source order.
    pub fn set_sort(&mut self, sort: Option<(usize, SortDirection)>) {
        let sort = sort.filter(|(index, _)| *index < self.headers.len());
        if self.sort != sort {
            self.sort = sort;
            self.reorder();
        }
    }
    fn reorder(&mut self) {
        self.order.clear();
        self.order.extend(0..self.rows.len());
        if let Some((index, direction)) = self.sort {
            let numeric = self.numeric.contains(&index);
            let numbers = numeric.then(|| {
                self.numeric_values.entry(index).or_insert_with(|| {
                    self.rows
                        .iter()
                        .map(|row| {
                            row.cells[index]
                                .trim()
                                .parse::<f64>()
                                .ok()
                                .filter(|v| v.is_finite())
                        })
                        .collect::<Vec<_>>()
                })
            });
            self.order.sort_by(|&a, &b| {
                let as_text = || self.rows[a].folded[index].cmp(&self.rows[b].folded[index]);
                let order = if let Some(values) = &numbers {
                    match (values[a], values[b]) {
                        (Some(x), Some(y)) => x.total_cmp(&y),
                        (None, None) => as_text(),
                        (Some(_), None) => return Ordering::Less,
                        (None, Some(_)) => return Ordering::Greater,
                    }
                } else {
                    as_text()
                };
                if direction == SortDirection::Ascending {
                    order
                } else {
                    order.reverse()
                }
            });
        }
        self.refilter();
    }
    pub(super) fn refilter(&mut self) {
        let needle = self.filter.trim().to_lowercase();
        self.visible.clear();
        if needle.is_empty() {
            self.visible.extend_from_slice(&self.order);
        } else {
            self.visible
                .extend(self.order.iter().copied().filter(|&index| {
                    self.rows[index]
                        .folded
                        .iter()
                        .any(|text| text.contains(&needle))
                }));
        }
        self.reset_scroll = true;
    }
    /// All selected source indices, including filtered-out rows.
    pub fn selected(&self) -> &BTreeSet<usize> {
        self.selection.items()
    }
    /// Most recent selected source index, falling back to the first selection.
    pub fn selected_row(&self) -> Option<usize> {
        self.selection.primary().copied()
    }
    /// Clear the selection and range anchor.
    pub fn clear_selection(&mut self) {
        self.selection.clear();
    }
    /// Select by visible position. Returns false for an invalid position.
    pub fn select(&mut self, position: usize, mode: SelectionMode) -> bool {
        self.selection.select(&self.visible, position, mode)
    }
    pub(super) fn cursor_position(&self) -> Option<usize> {
        self.selection.cursor_position(&self.visible)
    }
    pub(super) fn filter_mut(&mut self) -> &mut String {
        &mut self.filter
    }
}
