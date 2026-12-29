use crate::{Date, IconButton, Size, Type, icons::Lucide};
use egui::{Key, Modifiers, Response, Ui, Widget, vec2};

#[derive(Clone, Copy)]
struct MonthView {
    first: Date,
    selection: Date,
}

/// Inline Gregorian calendar. Browsing months leaves the selected date unchanged.
pub struct Calendar<'a> {
    selected: &'a mut Date,
}
impl<'a> Calendar<'a> {
    /// Bind a civil date. Weeks start on Monday.
    pub fn new(selected: &'a mut Date) -> Self {
        Self { selected }
    }
}
impl Widget for Calendar<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let id = ui.next_auto_id().with("calendar");
        let old = *self.selected;
        let mut first = ui
            .ctx()
            .data(|d| d.get_temp::<MonthView>(id))
            .filter(|v| v.selection == old)
            .map_or(old.first_of_month(), |v| v.first);
        let mut r = ui
            .vertical(|ui| {
                ui.set_width(ui.available_width().min(350.));
                ui.spacing_mut().item_spacing = vec2(3., 3.);
                ui.horizontal(|ui| {
                    let previous = first.yesterday().ok().map(Date::first_of_month);
                    let next = first.last_of_month().tomorrow().ok();
                    if ui
                        .add_enabled(
                            previous.is_some(),
                            IconButton::new(Lucide::ChevronLeft, "Previous month")
                                .size(Size::Small),
                        )
                        .clicked()
                    {
                        first = previous.unwrap();
                    }
                    let width =
                        (ui.available_width() - Size::Small.height(crate::Theme::current(ui)) - 3.)
                            .max(1.);
                    ui.add_sized(
                        [width, 28.],
                        egui::Label::new(Type::Button.text(first.strftime("%B %Y").to_string())),
                    );
                    if ui
                        .add_enabled(
                            next.is_some(),
                            IconButton::new(Lucide::ChevronRight, "Next month").size(Size::Small),
                        )
                        .clicked()
                    {
                        first = next.unwrap();
                    }
                });
                let offset = first.weekday().to_monday_zero_offset() as usize;
                let cell = vec2(((ui.available_width() - 18.) / 7.).floor().max(1.), 28.);
                ui.horizontal(|ui| {
                    for name in ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"] {
                        ui.add_sized(cell, egui::Label::new(Type::Caption.text(name).weak()));
                    }
                });
                let length = first.days_in_month() as usize;
                let mut focus = None;
                let mut targets = Vec::with_capacity(length);
                for week in 0..(offset + length).div_ceil(7) {
                    ui.horizontal(|ui| {
                        for day in 0..7 {
                            let index = week * 7 + day;
                            if index < offset {
                                ui.allocate_space(cell);
                                continue;
                            }
                            let number = index - offset + 1;
                            if number > length {
                                break;
                            }
                            let date =
                                Date::new(first.year(), first.month(), number as i8).unwrap();
                            let response = ui
                                .add_sized(
                                    cell,
                                    egui::Button::selectable(date == old, number.to_string()),
                                )
                                .on_hover_text(date.to_string());
                            targets.push(response.id);
                            if response.clicked() {
                                *self.selected = date;
                            }
                            if response.enabled() && response.has_focus() {
                                let delta = ui.input_mut(|i| {
                                    [
                                        (Key::ArrowLeft, -1),
                                        (Key::ArrowRight, 1),
                                        (Key::ArrowUp, -7),
                                        (Key::ArrowDown, 7),
                                    ]
                                    .into_iter()
                                    .find_map(|(key, days)| {
                                        i.consume_key(Modifiers::NONE, key).then_some(days)
                                    })
                                });
                                if let Some(delta) = delta
                                    && let Some(day) = number.checked_add_signed(delta)
                                    && day > 0
                                    && day <= length
                                {
                                    *self.selected =
                                        Date::new(first.year(), first.month(), day as i8).unwrap();
                                    focus = Some(day - 1);
                                }
                            }
                        }
                    });
                }
                if let Some(index) = focus {
                    ui.ctx().memory_mut(|m| m.request_focus(targets[index]));
                }
            })
            .response;
        ui.ctx().data_mut(|d| {
            d.insert_temp(
                id,
                MonthView {
                    first,
                    selection: *self.selected,
                },
            )
        });
        if old != *self.selected {
            r.mark_changed();
            ui.ctx().request_repaint();
        }
        r
    }
}
