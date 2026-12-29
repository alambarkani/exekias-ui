use super::{Alert, Severity, StatusIndicator};
use crate::{IconButton, Size, Theme, ThemeExt, icons::Lucide};
use egui::{Align2, Area, Order, Ui, vec2};
use std::collections::VecDeque;

/// An owned message for the notification queue.
pub struct Toast {
    severity: Severity,
    message: String,
    seconds: f32,
}
impl Toast {
    /// Create a four-second notification.
    pub fn new(severity: Severity, message: impl Into<String>) -> Self {
        Self {
            severity,
            message: message.into(),
            seconds: 4.,
        }
    }
    /// Set the visible lifetime in seconds.
    pub fn duration(mut self, seconds: f32) -> Self {
        if seconds.is_finite() {
            self.seconds = seconds.clamp(0.1, 3600.);
        }
        self
    }
}
struct Entry {
    id: u64,
    toast: Toast,
    expires: f64,
}
/// Retain the last 100 messages and display up to four transient notifications.
#[derive(Default)]
pub struct NotificationCenter {
    entries: VecDeque<Entry>,
    serial: u64,
}
impl NotificationCenter {
    /// Queue a message and schedule the next repaint.
    pub fn push(&mut self, ui: &Ui, toast: Toast) {
        self.serial = self.serial.wrapping_add(1);
        let expires = ui.input(|i| i.time) + f64::from(toast.seconds);
        self.entries.push_front(Entry {
            id: self.serial,
            toast,
            expires,
        });
        self.entries.truncate(100);
        ui.ctx().request_repaint();
    }
    /// Number of retained messages.
    pub fn len(&self) -> usize {
        self.entries.len()
    }
    /// Whether the history is empty.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
    /// Remove history and pending toasts.
    pub fn clear(&mut self) {
        self.entries.clear();
    }
    /// Number of currently unexpired messages.
    pub fn pending(&self, ui: &Ui) -> usize {
        let now = ui.input(|i| i.time);
        self.entries
            .iter()
            .filter(|entry| entry.expires > now)
            .count()
    }
    /// Show a scrollable history with dismissal controls.
    pub fn show(&mut self, ui: &mut Ui) {
        if self.is_empty() {
            ui.weak("No notifications");
            return;
        }
        if ui.button("Clear all").clicked() {
            self.clear();
            return;
        }
        egui::ScrollArea::vertical()
            .max_height(120.)
            .show(ui, |ui| {
                self.entries.retain(|entry| {
                    ui.push_id(entry.id, |ui| {
                        ui.horizontal(|ui| {
                            let remove = ui
                                .add(
                                    IconButton::new(Lucide::X, "Remove notification")
                                        .size(Size::Small),
                                )
                                .clicked();
                            ui.add(StatusIndicator::new(
                                entry.toast.severity,
                                &entry.toast.message,
                            ));
                            !remove
                        })
                        .inner
                    })
                    .inner
                });
            });
    }
    /// Paint transient messages above the viewport. Use one stable salt per queue.
    pub fn show_toasts(&mut self, ui: &Ui, salt: &str) {
        let now = ui.input(|i| i.time);
        if self.pending(ui) == 0 {
            return;
        }
        let t = Theme::current(ui);
        Area::new(ui.make_persistent_id(salt))
            .anchor(Align2::RIGHT_BOTTOM, vec2(-16., -16.))
            .order(Order::Foreground)
            .movable(false)
            .show(ui.ctx(), |ui| {
                ui.with_theme(t, |ui| {
                    ui.set_width((ui.ctx().content_rect().width() - 32.).clamp(64., 340.));
                    for entry in self
                        .entries
                        .iter_mut()
                        .filter(|entry| entry.expires > now)
                        .take(4)
                    {
                        ui.ctx()
                            .request_repaint_after_secs((entry.expires - now) as f32);
                        ui.push_id(entry.id, |ui| {
                            ui.horizontal_top(|ui| {
                                if ui
                                    .add(
                                        IconButton::new(Lucide::X, "Dismiss toast")
                                            .size(Size::Small),
                                    )
                                    .clicked()
                                {
                                    entry.expires = now;
                                }
                                ui.add(Alert::new(entry.toast.severity, &entry.toast.message));
                            });
                        });
                    }
                });
            });
    }
}
