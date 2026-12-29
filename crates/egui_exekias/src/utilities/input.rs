use egui::{
    Context, Event, Frame, InnerResponse, Key, KeyboardShortcut, Modifiers, Response, Stroke, Ui,
};
use std::{any::Any, sync::Arc};

/// Drag arbitrary typed data using a stable key within the parent UI.
pub fn drag_source<T: Any + Send + Sync, R>(
    ui: &mut Ui,
    key: impl std::hash::Hash + std::fmt::Debug,
    payload: T,
    contents: impl FnOnce(&mut Ui) -> R,
) -> InnerResponse<R> {
    if !ui.is_enabled() {
        return ui.scope(contents);
    }
    ui.dnd_drag_source(ui.make_persistent_id(key), payload, contents)
}

/// A themed typed drop target. The host applies the returned payload after rendering.
pub fn drop_zone<T: Any + Send + Sync, R>(
    ui: &mut Ui,
    contents: impl FnOnce(&mut Ui) -> R,
) -> (InnerResponse<R>, Option<Arc<T>>) {
    let theme = crate::Theme::current(ui);
    let frame = Frame::new()
        .inner_margin(10)
        .corner_radius(theme.radius)
        .stroke(Stroke::new(1., theme.colors.border))
        .fill(theme.colors.surface);
    if !ui.is_enabled() {
        return (frame.show(ui, contents), None);
    }
    ui.dnd_drop_zone(frame, contents)
}

/// One clipboard action received by a focused custom control.
#[derive(Debug, PartialEq, Eq)]
pub enum ClipboardEvent {
    /// Copy the current selection.
    Copy,
    /// Copy and remove the selection.
    Cut,
    /// Text delivered by the platform.
    Paste(String),
}
/// Clipboard requests use the host egui integration.
pub struct Clipboard;
impl Clipboard {
    /// Ask the host to write text.
    pub fn copy(ctx: &Context, text: impl Into<String>) {
        ctx.copy_text(text.into());
    }
    /// Ask the host to write an image.
    pub fn copy_image(ctx: &Context, image: egui::ColorImage) {
        ctx.copy_image(image);
    }
    /// Focus the destination and request asynchronous paste where supported.
    pub fn request_paste(target: &Response) {
        if target.enabled() {
            target.request_focus();
            target
                .ctx
                .send_viewport_cmd(egui::ViewportCommand::RequestPaste);
        }
    }
    /// Consume one pending action only when this custom control owns focus.
    pub fn take(target: &Response) -> Option<ClipboardEvent> {
        if !target.enabled() || !target.has_focus() {
            return None;
        }
        target.ctx.input_mut(|input| {
            let index = input
                .events
                .iter()
                .position(|event| matches!(event, Event::Copy | Event::Cut | Event::Paste(_)))?;
            match input.events.remove(index) {
                Event::Copy => Some(ClipboardEvent::Copy),
                Event::Cut => Some(ClipboardEvent::Cut),
                Event::Paste(text) => Some(ClipboardEvent::Paste(text)),
                _ => unreachable!(),
            }
        })
    }
}

/// An exact keyboard gesture consumed once, ignoring key repeats and focused text editors by default.
#[derive(Clone, Copy)]
pub struct Shortcut {
    binding: KeyboardShortcut,
    while_editing: bool,
}
impl Shortcut {
    /// Bind the given logical key and modifiers.
    pub const fn new(modifiers: Modifiers, key: Key) -> Self {
        Self {
            binding: KeyboardShortcut::new(modifiers, key),
            while_editing: false,
        }
    }
    /// Command on macOS and Ctrl on other platforms.
    pub const fn command(key: Key) -> Self {
        Self::new(Modifiers::COMMAND, key)
    }
    /// Allow a global command to run during text input.
    pub fn while_editing(mut self, enabled: bool) -> Self {
        self.while_editing = enabled;
        self
    }
    /// Format the binding for the current platform.
    pub fn label(self, ctx: &Context) -> String {
        ctx.format_shortcut(&self.binding)
    }
    /// Consume a matching press when the UI is enabled.
    pub fn consume(self, ui: &Ui) -> bool {
        if !ui.is_enabled() || (!self.while_editing && ui.ctx().text_edit_focused()) {
            return false;
        }
        ui.input_mut(|input|{
            let matching_press=|event:&Event|{
                matches!(event,Event::Key {key, pressed:true, repeat:false, modifiers,..}
                    if *key==self.binding.logical_key && modifiers.matches_exact(self.binding.modifiers))
            };
            let Some(index)=input.events.iter().position(matching_press) else{return false;};
            input.events.remove(index);
            true
        })
    }
}
