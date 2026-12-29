use crate::{IconButton, Size, Theme, icons::Lucide};
use egui::{Frame, Key, Modifiers, Response, Stroke, Ui, Widget};

#[derive(Clone, Copy, PartialEq)]
enum Style {
    Tabs,
    Sidebar,
    Bar,
    Steps,
}

fn destinations(ui: &mut Ui, selected: &mut usize, labels: &[&str], style: Style) -> Response {
    let vertical = style == Style::Sidebar;
    let before = *selected;
    let mut focus = None;
    let mut ids = Vec::with_capacity(labels.len());
    let color = Theme::current(ui).colors.focus;
    let mut draw = |ui: &mut Ui| {
        for (index, &label) in labels.iter().enumerate() {
            let current = before == index;
            let r = if style == Style::Steps {
                ui.selectable_label(current, format!("{}. {label}", index + 1))
            } else if vertical {
                ui.add_sized(
                    [ui.available_width(), 32.],
                    egui::Button::selectable(current, label),
                )
            } else {
                ui.selectable_label(current, label)
            };
            ids.push(r.id);
            if current && style == Style::Tabs {
                ui.painter().line_segment(
                    [r.rect.left_bottom(), r.rect.right_bottom()],
                    Stroke::new(2., color),
                );
            }
            if r.clicked() {
                *selected = index;
            }
            if r.has_focus() && r.enabled() {
                let (previous, next) = if vertical {
                    (Key::ArrowUp, Key::ArrowDown)
                } else {
                    (Key::ArrowLeft, Key::ArrowRight)
                };
                focus = ui.input_mut(|i| {
                    if i.consume_key(Modifiers::NONE, previous) {
                        Some(index.checked_sub(1).unwrap_or(labels.len() - 1))
                    } else if i.consume_key(Modifiers::NONE, next) {
                        Some((index + 1) % labels.len())
                    } else if i.consume_key(Modifiers::NONE, Key::Home) {
                        Some(0)
                    } else if i.consume_key(Modifiers::NONE, Key::End) {
                        Some(labels.len() - 1)
                    } else {
                        None
                    }
                });
            }
        }
    };
    let mut r = match style {
        Style::Sidebar => ui.vertical(draw).response,
        Style::Bar => {
            Frame::new()
                .inner_margin(6)
                .fill(Theme::current(ui).colors.surface)
                .corner_radius(8)
                .show(ui, |ui| ui.horizontal_wrapped(&mut draw))
                .response
        }
        _ => ui.horizontal_wrapped(draw).response,
    };
    if let Some(index) = focus {
        *selected = index;
        ui.ctx()
            .memory_mut(|memory| memory.request_focus(ids[index]));
    }
    if before != *selected {
        r.mark_changed();
        ui.ctx().request_repaint();
    }
    r
}

macro_rules! destination_widget {
    ($name:ident,$style:ident,$doc:literal) => {
        #[doc=$doc]
        pub struct $name<'a> {
            selected: &'a mut usize,
            labels: &'a [&'a str],
        }
        impl<'a> $name<'a> {
            /// Bind an index and ordered labels. Arrow keys move between destinations.
            pub fn new(selected: &'a mut usize, labels: &'a [&'a str]) -> Self {
                Self { selected, labels }
            }
        }
        impl Widget for $name<'_> {
            fn ui(self, ui: &mut Ui) -> Response {
                destinations(ui, self.selected, self.labels, Style::$style)
            }
        }
    };
}
destination_widget!(Tabs, Tabs, "Underlined tabs for switching local views.");
destination_widget!(
    Sidebar,
    Sidebar,
    "A full-width vertical list of destinations."
);
destination_widget!(
    NavigationBar,
    Bar,
    "A horizontal bar for switching application sections."
);
destination_widget!(Stepper, Steps, "Numbered stages for a multi-step task.");

/// An ordered trail whose ancestors can be activated.
pub struct Breadcrumbs<'a>(&'a [&'a str]);
impl<'a> Breadcrumbs<'a> {
    /// Provide ancestors followed by the current location.
    pub fn new(path: &'a [&'a str]) -> Self {
        Self(path)
    }
    /// Return the clicked ancestor index.
    pub fn show(self, ui: &mut Ui) -> Option<usize> {
        let mut clicked = None;
        ui.horizontal_wrapped(|ui| {
            for (index, label) in self.0.iter().enumerate() {
                if index + 1 == self.0.len() {
                    ui.label(*label);
                } else {
                    if ui.link(*label).clicked() {
                        clicked = Some(index);
                    }
                    ui.add(
                        Lucide::ChevronRight
                            .size(13.)
                            .color(Theme::current(ui).colors.secondary),
                    );
                }
            }
        });
        clicked
    }
}

/// A bounded pager with zero-based application state.
pub struct Pagination<'a> {
    page: &'a mut usize,
    count: usize,
}
impl<'a> Pagination<'a> {
    /// Pass the total number of pages, including zero for empty results.
    pub fn new(page: &'a mut usize, count: usize) -> Self {
        Self { page, count }
    }
}
impl Widget for Pagination<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let old = *self.page;
        let mut page = old.min(self.count.saturating_sub(1));
        let mut r = ui
            .horizontal(|ui| {
                if ui
                    .add_enabled(
                        page > 0,
                        IconButton::new(Lucide::ChevronLeft, "Previous page").size(Size::Small),
                    )
                    .clicked()
                {
                    page -= 1;
                }
                ui.label(format!(
                    "{} of {}",
                    if self.count == 0 { 0 } else { page + 1 },
                    self.count
                ));
                if ui
                    .add_enabled(
                        page + 1 < self.count,
                        IconButton::new(Lucide::ChevronRight, "Next page").size(Size::Small),
                    )
                    .clicked()
                {
                    page += 1;
                }
            })
            .response;
        if ui.is_enabled() && old != page {
            *self.page = page;
            r.mark_changed();
        }
        r
    }
}
