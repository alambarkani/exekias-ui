use super::{GridModel, SortDirection, Table, TableColumn};
use crate::SelectionMode;
use crate::{Theme, Type};
use egui::{Align, Key, Layout, Response, Role, ScrollArea, Sense, Ui, WidgetInfo};

/// Result of a single grid frame. Row numbers refer to original source positions.
pub struct GridResponse {
    /// Interaction and focus for the grid body.
    pub response: Response,
    /// Current primary selection, including a hidden selection.
    pub selected_row: Option<usize>,
    /// A double-clicked row or an Enter activation in this frame.
    pub activated_row: Option<usize>,
    /// Number of rows matching the current query.
    pub matching_rows: usize,
    /// Number of rows visited by the virtualized renderer.
    pub rendered_rows: usize,
}

/// Sortable, resizable table with a fixed header and virtualized body.
pub struct DataGrid<'a> {
    id: &'a str,
    model: &'a mut GridModel,
    height: f32,
    row_height: f32,
    filterable: bool,
    multiple: bool,
    offset: Option<f32>,
}
impl<'a> DataGrid<'a> {
    /// Use a unique stable ID to retain widths and scroll position.
    pub fn new(id: &'a str, model: &'a mut GridModel) -> Self {
        Self {
            id,
            model,
            height: 320.,
            row_height: 26.,
            filterable: true,
            multiple: true,
            offset: None,
        }
    }
    /// Maximum body height excluding the header and filter.
    pub fn height(mut self, height: f32) -> Self {
        self.height = height.max(24.);
        self
    }
    /// Fixed inner height in points, excluding vertical cell margins.
    pub fn row_height(mut self, height: f32) -> Self {
        self.row_height = height.max(18.);
        self
    }
    /// Hide the built-in filter when a parent supplies its own.
    pub fn filterable(mut self, enabled: bool) -> Self {
        self.filterable = enabled;
        self
    }
    /// Enable Ctrl/Cmd toggling and Shift range selection.
    pub fn multi_select(mut self, enabled: bool) -> Self {
        self.multiple = enabled;
        self
    }
    /// Override the body scroll position in points for this frame.
    pub fn scroll_offset(mut self, offset: f32) -> Self {
        self.offset = Some(offset.max(0.));
        self
    }
    /// Render only the visible slice, plus the table's overscan rows.
    pub fn show(self, ui: &mut Ui) -> GridResponse {
        ui.push_id(self.id, |ui| self.draw(ui)).inner
    }
    fn keyboard(&mut self, ui: &Ui, id: egui::Id) -> (Option<usize>, bool, Option<usize>) {
        let mut activated_row = None;
        let mut changed = false;
        let mut scroll_to = None;
        if ui.is_enabled()
            && ui.ctx().memory(|m| m.has_focus(id))
            && !self.model.visible().is_empty()
        {
            let (up, down, enter, shift) = ui.input(|i| {
                (
                    i.key_pressed(Key::ArrowUp),
                    i.key_pressed(Key::ArrowDown),
                    i.key_pressed(Key::Enter),
                    i.modifiers.shift,
                )
            });
            if up || down {
                let last = self.model.visible().len() - 1;
                let position =
                    self.model
                        .cursor_position()
                        .map_or(if up { last } else { 0 }, |p| {
                            if up {
                                p.saturating_sub(1)
                            } else {
                                (p + 1).min(last)
                            }
                        });
                changed = self.model.select(
                    position,
                    if shift && self.multiple {
                        SelectionMode::Range
                    } else {
                        SelectionMode::Replace
                    },
                );
                scroll_to = Some(position);
            }
            if enter && let Some(index) = self.model.cursor_position() {
                activated_row = Some(self.model.visible()[index]);
            }
        }

        (activated_row, changed, scroll_to)
    }
    fn draw(mut self, ui: &mut Ui) -> GridResponse {
        if self.filterable
            && ui
                .add(
                    egui::TextEdit::singleline(self.model.filter_mut())
                        .hint_text("Filter rows…")
                        .margin(8)
                        .desired_width(f32::INFINITY),
                )
                .changed()
        {
            self.model.refilter();
        }
        let id = ui.make_persistent_id("grid-body");
        let (mut activated_row, mut changed, scroll_to) = self.keyboard(ui, id);
        let width = ui.available_width();
        let count = self.model.headers().len();
        let mut rendered_rows = 0;
        let mut clicked = None;
        let output = ScrollArea::horizontal()
            .id_salt("grid-scroll")
            .auto_shrink([false, true])
            .show(ui, |ui| {
                ui.set_width(width.max(count as f32 * 96.));
                if count == 0 {
                    return ui.weak("No columns").rect;
                }
                let initial = (ui.available_width() / count as f32 - 14.).max(70.);
                let ctx = ui.ctx().clone();
                let mut table = Table::new(ui)
                    .id_salt("grid-columns")
                    .resizable(true)
                    .striped(true)
                    .sense(Sense::CLICK)
                    .cell_layout(Layout::left_to_right(Align::Center))
                    .cell_margin(egui::Margin::symmetric(6, 3))
                    .min_scrolled_height(0.)
                    .max_scroll_height(self.height);
                for _ in 0..count {
                    table = table.column(TableColumn::initial(initial).clip(true).at_least(48.));
                }
                if let Some(index) = scroll_to {
                    table = table.scroll_to_row(index, None);
                } else if let Some(offset) = self.offset {
                    table = table.vertical_scroll_offset(offset);
                } else if self.model.reset_scroll {
                    table = table.vertical_scroll_offset(0.);
                }
                self.model.reset_scroll = false;
                let mut sort_request = None;
                let table = table.header(28., |mut row| {
                    for (index, label) in self.model.headers().iter().enumerate() {
                        row.col(|ui| {
                            let active = self
                                .model
                                .sort()
                                .filter(|(i, _)| *i == index)
                                .map(|(_, d)| d);
                            let suffix = match active {
                                None => "",
                                Some(SortDirection::Ascending) => " ↑",
                                Some(SortDirection::Descending) => " ↓",
                            };
                            let text = Type::Button.text(format!("{label}{suffix}"));
                            let text = if active.is_some() {
                                text.color(Theme::current(ui).colors.focus)
                            } else {
                                text
                            };
                            if ui
                                .add_sized(
                                    [ui.available_width(), 26.],
                                    egui::Button::new(text).frame(false).truncate(),
                                )
                                .clicked()
                            {
                                sort_request = Some(index);
                            }
                        });
                    }
                });
                if let Some(index) = sort_request {
                    let next = match self.model.sort() {
                        Some((i, SortDirection::Ascending)) if i == index => {
                            Some((index, SortDirection::Descending))
                        }
                        Some((i, SortDirection::Descending)) if i == index => None,
                        _ => Some((index, SortDirection::Ascending)),
                    };
                    self.model.set_sort(next);
                    ctx.request_repaint();
                }
                let result = table.body(|mut body| {
                    if self.model.visible().is_empty() {
                        body.ui_mut().weak("No matching rows");
                        return;
                    }
                    body.rows(self.row_height, self.model.visible().len(), |mut row| {
                        rendered_rows += 1;
                        let position = row.index();
                        let source = self.model.visible()[position];
                        row.set_selected(self.model.selected().contains(&source));
                        for cell in self.model.row(source).unwrap() {
                            row.col(|ui| {
                                ui.add(
                                    egui::Label::new(cell.as_str()).selectable(false).truncate(),
                                );
                            });
                        }
                        let response = row.response();
                        if response.clicked() {
                            clicked = Some(position);
                        }
                        if response.double_clicked() {
                            activated_row = Some(source);
                        }
                    });
                });
                result.inner_rect
            });
        let mut response = ui.interact(
            output.inner.intersect(output.inner_rect),
            id,
            Sense::focusable_noninteractive(),
        );
        if let Some(position) = clicked {
            let modifiers = ui.input(|i| i.modifiers);
            let mode = if self.multiple {
                SelectionMode::from_modifiers(modifiers)
            } else {
                SelectionMode::Replace
            };
            changed = self.model.select(position, mode);
            response.request_focus();
        }
        if changed {
            response.mark_changed();
            ui.ctx().request_repaint();
        }
        response.widget_info(|| WidgetInfo::labeled(Role::Grid, ui.is_enabled(), self.id));
        crate::focus(ui, &response, response.rect, 4, Theme::current(ui));
        GridResponse {
            response,
            selected_row: self.model.selected_row(),
            activated_row,
            matching_rows: self.model.visible().len(),
            rendered_rows,
        }
    }
}
