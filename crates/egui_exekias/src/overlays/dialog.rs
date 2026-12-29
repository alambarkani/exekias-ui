use crate::{Button, IconButton, Size, Theme, ThemeExt, Type, Variant, icons::Lucide};
use egui::{Align, Align2, Frame, Layout, Modal, ScrollArea, Stroke, Ui, Vec2};

#[derive(Clone, Copy)]
enum Placement {
    Center,
    Right,
    Bottom,
}

/// Centered modal with a title, close button and focus restoration.
pub struct Dialog<'a> {
    title: &'a str,
    placement: Placement,
    width: f32,
}
impl<'a> Dialog<'a> {
    /// Create a centered dialog.
    pub fn new(title: &'a str) -> Self {
        Self {
            title,
            placement: Placement::Center,
            width: 400.,
        }
    }
    /// Preferred body width, limited to the viewport.
    pub fn width(mut self, width: f32) -> Self {
        self.width = width.max(1.);
        self
    }
    /// Call each frame. Escape, the backdrop, the close button or ui.close() dismiss it.
    pub fn show<R>(
        self,
        ui: &mut Ui,
        open: &mut bool,
        contents: impl FnOnce(&mut Ui) -> R,
    ) -> Option<R> {
        let id = ui.next_auto_id().with("exekias-dialog");
        ui.skip_ahead_auto_ids(1);
        let ctx = ui.ctx().clone();
        let focus_id = id.with("return-focus");
        if !*open {
            restore_focus(&ctx, focus_id);
            return None;
        }
        let opening = ctx
            .data(|d| d.get_temp::<Option<egui::Id>>(focus_id))
            .is_none();
        if opening {
            let previous = ctx.memory(|m| m.focused());
            ctx.data_mut(|d| d.insert_temp(focus_id, previous));
        }
        let theme = Theme::current(ui);
        let screen = ctx.content_rect();
        let width = (screen.width() - 42.).max(1.);
        let height = (screen.height() - 42.).max(1.);
        let anchor = match self.placement {
            Placement::Center => Align2::CENTER_CENTER,
            Placement::Right => Align2::RIGHT_CENTER,
            Placement::Bottom => Align2::CENTER_BOTTOM,
        };
        let area = Modal::default_area(id).anchor(anchor, Vec2::ZERO);
        let frame = Frame::new()
            .fill(theme.colors.surface)
            .corner_radius(12)
            .inner_margin(20)
            .stroke(Stroke::new(1., theme.colors.border))
            .shadow(ui.visuals().window_shadow);
        let result = Modal::new(id).frame(frame).area(area).show(&ctx, |ui| {
            ui.with_theme(theme, |ui| {
                ui.set_width(if matches!(self.placement, Placement::Bottom) {
                    width
                } else {
                    width.min(self.width)
                });
                if matches!(self.placement, Placement::Right) {
                    ui.set_min_height(height);
                }
                ui.horizontal(|ui| {
                    ui.label(Type::H3.text(self.title));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let close = ui.add(IconButton::new(Lucide::X, "Close").size(Size::Small));
                        if opening {
                            close.request_focus();
                        }
                        if close.clicked() {
                            ui.close();
                        }
                    });
                });
                ui.add_space(6.);
                ScrollArea::vertical()
                    .max_height((height - 52.).max(1.))
                    .show(ui, contents)
                    .inner
            })
            .inner
        });
        if result.should_close() {
            *open = false;
            restore_focus(&ctx, focus_id);
            ctx.request_repaint();
        }
        Some(result.inner)
    }
}
fn restore_focus(ctx: &egui::Context, id: egui::Id) {
    if let Some(Some(previous)) = ctx.data_mut(|d| d.remove_temp::<Option<egui::Id>>(id)) {
        ctx.memory_mut(|m| m.request_focus(previous));
    }
}

/// A modal surface anchored to the right edge.
pub struct Drawer<'a>(Dialog<'a>);
impl<'a> Drawer<'a> {
    /// Create the titled surface.
    pub fn new(title: &'a str) -> Self {
        Self(Dialog {
            placement: Placement::Right,
            ..Dialog::new(title)
        })
    }
    /// Render while open, using the same dismissal rules as Dialog.
    pub fn show<R>(
        self,
        ui: &mut Ui,
        open: &mut bool,
        contents: impl FnOnce(&mut Ui) -> R,
    ) -> Option<R> {
        self.0.show(ui, open, contents)
    }
}
/// A modal surface anchored to the bottom edge.
pub struct Sheet<'a>(Dialog<'a>);
impl<'a> Sheet<'a> {
    /// Create the titled surface.
    pub fn new(title: &'a str) -> Self {
        Self(Dialog {
            placement: Placement::Bottom,
            ..Dialog::new(title)
        })
    }
    /// Render while open, using the same dismissal rules as Dialog.
    pub fn show<R>(
        self,
        ui: &mut Ui,
        open: &mut bool,
        contents: impl FnOnce(&mut Ui) -> R,
    ) -> Option<R> {
        self.0.show(ui, open, contents)
    }
}

/// An explicit choice that never treats dismissal as approval.
pub struct ConfirmationDialog<'a> {
    title: &'a str,
    message: &'a str,
    action: &'a str,
    destructive: bool,
}
impl<'a> ConfirmationDialog<'a> {
    /// Supply a question and its consequences.
    pub fn new(title: &'a str, message: &'a str) -> Self {
        Self {
            title,
            message,
            action: "Confirm",
            destructive: false,
        }
    }
    /// Specify an explicit affirmative verb.
    pub fn action(mut self, action: &'a str) -> Self {
        self.action = action;
        self
    }
    /// Use destructive action styling.
    pub fn destructive(mut self) -> Self {
        self.destructive = true;
        self
    }
    /// Return Some(true) only for explicit approval, Some(false) for cancellation and None while pending or closed.
    pub fn show(self, ui: &mut Ui, open: &mut bool) -> Option<bool> {
        let was_open = *open;
        let accepted = Dialog::new(self.title).show(ui, open, |ui| {
            ui.label(self.message);
            ui.add_space(12.);
            ui.horizontal_wrapped(|ui| {
                if ui
                    .add(Button::new("Cancel").variant(Variant::Secondary))
                    .clicked()
                {
                    ui.close();
                }
                let confirm = ui.add(Button::new(self.action).variant(if self.destructive {
                    Variant::Destructive
                } else {
                    Variant::Primary
                }));
                if confirm.clicked() {
                    ui.close();
                }
                confirm.clicked()
            })
            .inner
        });
        if was_open && !*open {
            Some(accepted.unwrap_or(false))
        } else {
            None
        }
    }
}
