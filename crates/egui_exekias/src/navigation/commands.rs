use crate::Dialog;
use egui::{Key, KeyboardShortcut, Modifiers, TextEdit, Ui};

/// Searchable command list with a keyboard cursor and optional application shortcut.
#[derive(Default)]
pub struct CommandPalette {
    open: bool,
    query: String,
    highlight: usize,
    focus_search: bool,
    shortcut: Option<KeyboardShortcut>,
}
impl CommandPalette {
    /// Install a shortcut consumed when show runs on an enabled UI.
    pub fn shortcut(mut self, shortcut: KeyboardShortcut) -> Self {
        self.shortcut = Some(shortcut);
        self
    }
    /// Start with an empty filter.
    pub fn open(&mut self) {
        self.open = true;
        self.query.clear();
        self.highlight = 0;
        self.focus_search = true;
    }
    /// Check whether the palette is active.
    pub fn is_open(&self) -> bool {
        self.open
    }
    /// Return the original index of the chosen command, even when filtered.
    pub fn show(&mut self, ui: &mut Ui, commands: &[&str]) -> Option<usize> {
        if !self.open
            && ui.is_enabled()
            && let Some(shortcut) = &self.shortcut
            && ui.input_mut(|i| i.consume_shortcut(shortcut))
        {
            self.open();
        }
        let mut selected = None;
        Dialog::new("Commands")
            .width(460.)
            .show(ui, &mut self.open, |ui| {
                let (up, down, enter) = ui.input_mut(|i| {
                    (
                        i.consume_key(Modifiers::NONE, Key::ArrowUp),
                        i.consume_key(Modifiers::NONE, Key::ArrowDown),
                        i.consume_key(Modifiers::NONE, Key::Enter),
                    )
                });
                let field = ui.add(
                    TextEdit::singleline(&mut self.query)
                        .hint_text("Search commands")
                        .margin(9)
                        .desired_width(f32::INFINITY),
                );
                if self.focus_search {
                    field.request_focus();
                    self.focus_search = false;
                }
                if field.changed() {
                    self.highlight = 0;
                }
                let filter = self.query.to_lowercase();
                let matches: Vec<_> = commands
                    .iter()
                    .enumerate()
                    .filter(|(_, name)| filter.is_empty() || name.to_lowercase().contains(&filter))
                    .collect();
                if matches.is_empty() {
                    ui.weak("No matching commands");
                    return;
                }
                let len = matches.len();
                self.highlight = self.highlight.min(len - 1);
                if up {
                    self.highlight = (self.highlight + len - 1) % len;
                }
                if down {
                    self.highlight = (self.highlight + 1) % len;
                }
                for (row, (index, name)) in matches.into_iter().enumerate() {
                    let current = row == self.highlight;
                    let r = ui.add_sized(
                        [ui.available_width(), 32.],
                        egui::Button::selectable(current, *name),
                    );
                    if current && (up || down || field.changed()) {
                        r.scroll_to_me(None);
                    }
                    if r.clicked() || (enter && current) {
                        selected = Some(index);
                        ui.close();
                        break;
                    }
                }
            });
        selected
    }
}
