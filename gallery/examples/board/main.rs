//! A local project board with typed drops, history and English and Greek labels.
mod model;
use egui::{Align, Frame, Key, Layout, Modifiers, Ui};
use egui_exekias::{icons::Lucide, prelude::*};
use model::{Board, Move, Task};

struct ProjectBoard {
    data: Board,
    messages: Messages,
    greek: bool,
}
impl ProjectBoard {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        egui_exekias::install(&cc.egui_ctx, Theme::dark());
        Self {
            data: Board::default(),
            messages: model::messages(),
            greek: false,
        }
    }
}
fn toolbar(ui: &mut Ui, board: &mut Board, lang: &Language<'_>) {
    let undo = Shortcut::command(Key::Z);
    let redo = Shortcut::new(Modifiers::COMMAND | Modifiers::SHIFT, Key::Z);
    ui.horizontal_wrapped(|ui| {
        let width = (ui.available_width() - 325.).clamp(160., 440.);
        let input = ui.add(
            egui::TextEdit::singleline(&mut board.draft)
                .hint_text(lang.text("new"))
                .margin(9)
                .desired_width(width),
        );
        let submit = input.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
        if ui
            .add_enabled(
                !board.draft.trim().is_empty(),
                Button::new(lang.text("add")).icon(Lucide::Plus),
            )
            .clicked()
            || submit
        {
            board.add();
            input.request_focus();
        }
        let command = |ui: &mut Ui, enabled, key: &str, shortcut: Shortcut| {
            ui.add_enabled(
                enabled,
                Button::new(lang.text(key)).variant(Variant::Secondary),
            )
            .on_hover_text(shortcut.label(ui.ctx()))
            .clicked()
                || (enabled && shortcut.consume(ui))
        };
        if command(ui, board.tasks.can_undo(), "undo", undo) {
            board.tasks.undo();
        }
        if command(ui, board.tasks.can_redo(), "redo", redo) {
            board.tasks.redo();
        }
    });
}
fn task_card(ui: &mut Ui, task: &Task, lang: &Language<'_>) -> Option<Move> {
    let c = Theme::current(ui).colors;
    let mut action = None;
    Frame::new()
        .corner_radius(7)
        .fill(c.elevated)
        .inner_margin(12)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            drag_source(ui, task.id, task.id, |ui| {
                ui.set_width(ui.available_width().min(400.));
                ui.add(
                    egui::Label::new(Type::Button.text(&task.title))
                        .wrap()
                        .selectable(false),
                );
            });
            ui.add_space(4.);
            ui.horizontal(|ui| {
                ui.weak(format!("EX–{:03}", task.id + 1));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let icon = |glyph, label| {
                        IconButton::new(glyph, lang.text(label)).size(Size::ExtraSmall)
                    };
                    if ui
                        .add_enabled(task.lane < 2, icon(Lucide::ChevronRight, "next"))
                        .clicked()
                    {
                        action = Some(Move {
                            id: task.id,
                            lane: task.lane + 1,
                        });
                    }
                    if ui
                        .add_enabled(task.lane > 0, icon(Lucide::ChevronLeft, "previous"))
                        .clicked()
                    {
                        action = Some(Move {
                            id: task.id,
                            lane: task.lane - 1,
                        });
                    }
                    if ui.add(icon(Lucide::Copy, "copy")).clicked() {
                        Clipboard::copy(ui.ctx(), &task.title);
                    }
                });
            });
        });
    action
}
fn column(ui: &mut Ui, lane: usize, tasks: &[Task], lang: &Language<'_>) -> Option<Move> {
    let c = Theme::current(ui).colors;
    let mut action = None;
    let (_, dropped) = drop_zone::<usize, _>(ui, |ui| {
        ui.set_width(ui.available_width());
        let cards = tasks.iter().filter(|t| t.lane == lane);
        let count = cards.clone().count();
        ui.horizontal(|ui| {
            let (circle, _) = ui.allocate_exact_size(egui::vec2(10., 10.), egui::Sense::hover());
            ui.painter()
                .circle_filled(circle.center(), 5., [c.muted, c.warning, c.success][lane]);
            ui.label(Type::H3.text(lang.text(["todo", "doing", "done"][lane])));
            ui.weak(count.to_string());
        });
        ui.add_space(6.);
        for task in cards {
            if let Some(movement) = ui.push_id(task.id, |ui| task_card(ui, task, lang)).inner {
                action = Some(movement);
            }
        }
        ui.add_space(6.);
        ui.vertical_centered(|ui| {
            ui.weak(lang.text("drop"));
        });
        ui.add_space(6.);
    });
    dropped.map(|id| Move { id: *id, lane }).or(action)
}
impl eframe::App for ProjectBoard {
    fn ui(&mut self, ui: &mut Ui, _: &mut eframe::Frame) {
        let c = Theme::current(ui).colors;
        ResizablePanel::top("title")
            .exact_size(58.)
            .frame(
                Frame::new()
                    .fill(c.sidebar)
                    .inner_margin(egui::Margin::symmetric(20, 0)),
            )
            .show(ui, |ui| {
                ui.horizontal_centered(|ui| {
                    ui.add(
                        Lucide::Amphora
                            .size(26.)
                            .color(egui::Color32::from_rgb(223, 135, 83)),
                    );
                    ui.label(Type::H3.text("Athena Board"));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.selectable_value(&mut self.greek, true, "Ελληνικά");
                        ui.selectable_value(&mut self.greek, false, "English");
                    });
                });
            });
        let lang = self
            .messages
            .language(if self.greek { "el-GR" } else { "en" });
        egui::CentralPanel::default()
            .frame(Frame::new().fill(c.background).inner_margin(22))
            .show(ui, |ui| {
                ScrollArea::vertical().show(ui, |ui| {
                    ui.label(Type::Display.text(lang.text("title")));
                    ui.weak(lang.text("hint"));
                    ui.add_space(12.);
                    toolbar(ui, &mut self.data, &lang);
                    ui.add_space(12.);
                    let tasks = self.data.tasks.current();
                    let total = tasks.len().to_string();
                    let done = tasks.iter().filter(|t| t.lane == 2).count().to_string();
                    ui.label(lang.format("progress", &[("done", &done), ("total", &total)]));
                    ui.add_space(6.);
                    let mut action = None;
                    let cols = if Breakpoints::new(560., 790.).current(ui) == WidthClass::Wide {
                        3
                    } else {
                        1
                    };
                    ui.columns(cols, |columns| {
                        for lane in 0..3 {
                            let movement = columns[lane % cols]
                                .push_id(lane, |ui| column(ui, lane, tasks, &lang))
                                .inner;
                            if movement.is_some() {
                                action = movement;
                            }
                        }
                    });
                    if let Some(action) = action {
                        self.data.move_task(action);
                    }
                });
            });
    }
}
#[cfg(not(target_arch = "wasm32"))]
fn main() -> eframe::Result {
    eframe::run_native(
        "Athena Board",
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default()
                .with_inner_size([1120., 746.])
                .with_min_inner_size([400., 480.]),
            ..Default::default()
        },
        Box::new(|cc| Ok(Box::new(ProjectBoard::new(cc)))),
    )
}
#[cfg(target_arch = "wasm32")]
#[path = "../../src/web.rs"]
mod web;
#[cfg(target_arch = "wasm32")]
fn main() {
    web::start(Box::new(|cc| Ok(Box::new(ProjectBoard::new(cc)))))
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Context, Event, PointerButton, Pos2, RawInput, Rect, vec2};

    #[test]
    fn dragging_a_task_in_either_direction_is_a_single_edit() {
        let ctx = Context::default();
        egui_exekias::install(&ctx, Theme::dark());
        let catalog = model::messages();
        let language = catalog.language("en");
        let mut data = Board::default();
        let mut render = |events| {
            let mut positions = std::collections::HashMap::new();
            let out = ctx.run_ui(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1120., 740.))),
                    events,
                    ..Default::default()
                },
                |ui| {
                    let mut action = None;
                    ui.columns(3, |columns| {
                        for (i, col) in columns.iter_mut().enumerate() {
                            if let Some(movement) = column(col, i, data.tasks.current(), &language)
                            {
                                action = Some(movement);
                            }
                        }
                    });
                    if let Some(movement) = action {
                        data.move_task(movement);
                    }
                },
            );
            for shape in &out.shapes {
                if let egui::Shape::Text(label) = &shape.shape {
                    positions.insert(label.galley.text().to_owned(), label.pos + vec2(8., 7.));
                }
            }
            out.drop_without_applying_deltas();
            (positions, data.tasks.current()[0].lane)
        };
        let button = |pos, pressed| Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        for (lane, title) in [(2, "Complete"), (0, "To do")] {
            let (labels, _) = render(vec![]);
            let from = labels["Photograph the red-figure vase"];
            let to = labels[title];
            render(vec![Event::PointerMoved(from), button(from, true)]);
            render(vec![Event::PointerMoved(from + vec2(24., 0.))]);
            render(vec![Event::PointerMoved(to)]);
            assert_eq!(render(vec![button(to, false)]).1, lane);
        }
        assert!(data.tasks.undo());
        assert_eq!(data.tasks.current()[0].lane, 2);
        assert!(data.tasks.undo());
        assert!(!data.tasks.can_undo());
    }
}
