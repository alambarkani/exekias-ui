use crate::{Theme, Type};
use egui::{Align, Layout, Response, ScrollArea, Ui, Widget, vec2};

/// A selectable list of short labels. For large collections use VirtualList.
pub struct List<'a> {
    selected: &'a mut Option<usize>,
    labels: &'a [&'a str],
}
impl<'a> List<'a> {
    /// Bind the current item index. None leaves the list unselected.
    pub fn new(selected: &'a mut Option<usize>, labels: &'a [&'a str]) -> Self {
        Self { selected, labels }
    }
}
impl Widget for List<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let before = *self.selected;
        let mut r = ui
            .vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 3.;
                for (index, &label) in self.labels.iter().enumerate() {
                    if ui
                        .add_sized(
                            [ui.available_width(), 32.],
                            egui::Button::selectable(before == Some(index), label).truncate(),
                        )
                        .clicked()
                    {
                        *self.selected = Some(index);
                    }
                }
            })
            .response;
        if before != *self.selected {
            r.mark_changed();
        }
        r
    }
}

/// Fixed-height rows built only when they reach the viewport.
pub struct VirtualList {
    count: usize,
    row_height: f32,
    height: f32,
    offset: Option<f32>,
}
impl VirtualList {
    /// Set total rows and inner row height, excluding egui spacing.
    pub fn new(count: usize, row_height: f32) -> Self {
        Self {
            count,
            row_height: row_height.max(1.),
            height: 320.,
            offset: None,
        }
    }
    /// Maximum scrollable height.
    pub fn height(mut self, height: f32) -> Self {
        self.height = height.max(1.);
        self
    }
    /// Override the vertical scroll offset for this frame.
    pub fn scroll_offset(mut self, offset: f32) -> Self {
        self.offset = Some(offset.max(0.));
        self
    }
    /// Paint the visible rows and return their source range including overscan.
    pub fn show(
        self,
        ui: &mut Ui,
        mut render: impl FnMut(&mut Ui, usize),
    ) -> std::ops::Range<usize> {
        let mut area = ScrollArea::vertical().max_height(self.height);
        if let Some(offset) = self.offset {
            area = area.vertical_scroll_offset(offset);
        }
        area.show_rows(ui, self.row_height, self.count, |ui, range| {
            for index in range.clone() {
                let (rect, _) = ui.allocate_exact_size(
                    vec2(ui.available_width(), self.row_height),
                    egui::Sense::hover(),
                );
                let mut row = ui.new_child(
                    egui::UiBuilder::new()
                        .id_salt(index)
                        .max_rect(rect)
                        .layout(Layout::left_to_right(Align::Center)),
                );
                row.shrink_clip_rect(rect);
                render(&mut row, index);
            }
            range
        })
        .inner
    }
}

/// A two-column collection of terms and descriptions.
pub struct DescriptionList<'a>(&'a [(&'a str, &'a str)]);
impl<'a> DescriptionList<'a> {
    /// Supply ordered label and value pairs.
    pub fn new(items: &'a [(&'a str, &'a str)]) -> Self {
        Self(items)
    }
}
impl Widget for DescriptionList<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let c = Theme::current(ui).colors;
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing = vec2(16., 10.);
            for &(key, value) in self.0 {
                ui.columns(2, |cols| {
                    cols[0].label(Type::Label.text(key).color(c.secondary));
                    cols[1].label(value);
                });
            }
        })
        .response
    }
}

/// Chronological events with a time label and description.
pub struct Timeline<'a>(&'a [(&'a str, &'a str)]);
impl<'a> Timeline<'a> {
    /// Events appear in caller-supplied order.
    pub fn new(events: &'a [(&'a str, &'a str)]) -> Self {
        Self(events)
    }
}
impl Widget for Timeline<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let c = Theme::current(ui).colors;
        ui.vertical(|ui| {
            let mut previous = None;
            for &(time, event) in self.0 {
                ui.horizontal_top(|ui| {
                    let (rect, _) = ui.allocate_exact_size(vec2(14., 18.), egui::Sense::hover());
                    let center = rect.center();
                    if let Some(start) = previous {
                        ui.painter().line_segment(
                            [start, center - vec2(0., 5.)],
                            egui::Stroke::new(1.5, c.border),
                        );
                    }
                    ui.painter().circle_filled(center, 4., c.focus);
                    previous = Some(center + vec2(0., 5.));
                    ui.label(Type::Code.text(time).color(c.secondary));
                    ui.label(event);
                });
            }
        })
        .response
    }
}
