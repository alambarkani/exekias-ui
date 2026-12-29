//! Local chat with a separate message history and draft per room.
mod demo;
use egui::{ScrollArea, Ui};
use egui_exekias::{icons::Lucide, prelude::*};

struct Room {
    name: &'static str,
    messages: Vec<(&'static str, String)>,
    draft: String,
}
impl Room {
    fn new(name: &'static str, history: &[(&'static str, &str)]) -> Self {
        Self {
            name,
            messages: history
                .iter()
                .map(|&(author, text)| (author, text.into()))
                .collect(),
            draft: String::new(),
        }
    }
    fn send(&mut self) {
        if !self.draft.trim().is_empty() {
            self.messages.push(("You", self.draft.trim().to_owned()));
            self.draft.clear();
        }
    }
    fn thread(&mut self, ui: &mut Ui) {
        let c = Theme::current(ui).colors;
        ScrollArea::vertical()
            .id_salt(self.name)
            .auto_shrink([false, false])
            .max_height((ui.available_height() - 76.).max(60.))
            .stick_to_bottom(true)
            .show(ui, |ui| {
                for (author, text) in &self.messages {
                    ui.add_space(10.);
                    ui.horizontal_top(|ui| {
                        ui.add(Avatar::new(author).size(36.));
                        egui::Frame::new()
                            .corner_radius(10)
                            .fill(if *author == "You" { c.hover } else { c.surface })
                            .inner_margin(14)
                            .show(ui, |ui| {
                                ui.vertical(|ui| {
                                    ui.label(Type::Label.text(*author).color(c.focus));
                                    ui.add(egui::Label::new(text).wrap());
                                });
                            });
                    });
                }
            });
        ui.add(Separator);
        ui.horizontal(|ui| {
            let input = ui
                .add(
                    egui::TextEdit::singleline(&mut self.draft)
                        .desired_width((ui.available_width() - 108.).max(60.))
                        .hint_text(format!("Message #{}", self.name))
                        .margin(10),
                )
                .accessible_name("Message");
            let enter = input.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            if ui
                .add_enabled(
                    !self.draft.trim().is_empty(),
                    Button::new("Send").icon(Lucide::Send),
                )
                .clicked()
                || enter
            {
                self.send();
                input.request_focus();
                ui.ctx().request_repaint();
            }
        });
    }
}
struct Chat {
    rooms: [Room; 3],
    active: usize,
}
impl Default for Chat {
    fn default() -> Self {
        Self {
            active: 0,
            rooms: [
                Room::new(
                    "studio",
                    &[
                        (
                            "Daphne",
                            "The first proofs are in. Which print should open the exhibition?",
                        ),
                        ("You", "I like the indigo sky in Night crossing."),
                        (
                            "Nikos",
                            "Let's hang it opposite the entrance, with a little more space on the left.",
                        ),
                        (
                            "Daphne",
                            "I'll bring the wide frame to the studio tomorrow.",
                        ),
                    ],
                ),
                Room::new(
                    "prints",
                    &[("Nikos", "The new paper samples are on the workbench.")],
                ),
                Room::new("notes", &[]),
            ],
        }
    }
}
impl demo::Demo for Chat {
    const NAME: &'static str = "Iris Chat";
    const SUBTITLE: &'static str = "Local demo · Messages stay in memory";
    fn content(&mut self, ui: &mut Ui) {
        ui.horizontal_wrapped(|ui| {
            for (index, room) in self.rooms.iter().enumerate() {
                ui.selectable_value(&mut self.active, index, format!("# {}", room.name));
            }
        });
        ui.add(Separator);
        let room = &mut self.rooms[self.active];
        if room.messages.is_empty() {
            ui.weak("Start the conversation.");
        }
        ui.push_id(self.active, |ui| room.thread(ui));
    }
}
fn main() -> eframe::Result {
    demo::run::<Chat>()
}

#[test]
fn send_keeps_other_drafts_and_rejects_blank_messages() {
    let mut chat = Chat::default();
    chat.rooms[0].draft = "unfinished".into();
    let notes = &mut chat.rooms[2];
    notes.draft = "   ".into();
    notes.send();
    notes.draft = "  Pack frames ".into();
    notes.send();
    assert_eq!(notes.messages, [("You", "Pack frames".into())]);
    assert!(notes.draft.is_empty());
    assert_eq!(chat.rooms[0].draft, "unfinished");
}
