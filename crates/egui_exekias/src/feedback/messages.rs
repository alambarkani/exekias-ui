use crate::{Theme, Type, icons::Lucide};
use egui::{Color32, Frame, Response, Stroke, Ui, Widget, vec2};

/// Semantic importance shared by alerts, badges and notifications.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    /// Neutral information.
    #[default]
    Info,
    /// Successful operation.
    Success,
    /// Requires attention.
    Warning,
    /// Failed operation.
    Error,
}
impl Severity {
    /// Accessible foreground adapted to the current scheme.
    pub fn color(self, theme: Theme) -> Color32 {
        let c = theme.colors;
        match self {
            Self::Info => c.info,
            Self::Success => c.success,
            Self::Warning => c.warning,
            Self::Error => {
                if theme.scheme == crate::Scheme::Porcelain {
                    c.destructive
                } else {
                    c.destructive.lerp_to_gamma(Color32::WHITE, 0.45)
                }
            }
        }
    }
    fn icon(self) -> Lucide {
        match self {
            Self::Info => Lucide::Info,
            Self::Success => Lucide::CircleCheck,
            Self::Warning => Lucide::TriangleAlert,
            Self::Error => Lucide::CircleX,
        }
    }
}

/// A persistent inline message with a severity icon.
pub struct Alert<'a> {
    severity: Severity,
    title: &'a str,
    message: &'a str,
}
impl<'a> Alert<'a> {
    /// Set a readable title and optional detail.
    pub fn new(severity: Severity, title: &'a str) -> Self {
        Self {
            severity,
            title,
            message: "",
        }
    }
    /// Supply context or a recovery instruction.
    pub fn detail(mut self, message: &'a str) -> Self {
        self.message = message;
        self
    }
}
impl Widget for Alert<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let t = Theme::current(ui);
        let color = self.severity.color(t);
        Frame::new()
            .inner_margin(12)
            .fill(t.colors.surface.lerp_to_gamma(color, 0.07))
            .stroke(Stroke::new(1., t.colors.border.lerp_to_gamma(color, 0.42)))
            .corner_radius(t.radius)
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal_top(|ui| {
                    ui.add(self.severity.icon().size(18.).color(color));
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 4.;
                        ui.label(Type::Button.text(self.title));
                        if !self.message.is_empty() {
                            ui.label(Type::Label.text(self.message).color(t.colors.secondary));
                        }
                    });
                });
            })
            .response
    }
}

/// A small text label tinted by severity.
pub struct Badge<'a> {
    label: &'a str,
    severity: Severity,
}
impl<'a> Badge<'a> {
    /// Set badge text.
    pub fn new(label: &'a str) -> Self {
        Self {
            label,
            severity: Severity::Info,
        }
    }
    /// Override the informational default.
    pub fn severity(mut self, severity: Severity) -> Self {
        self.severity = severity;
        self
    }
}
impl Widget for Badge<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let t = Theme::current(ui);
        let color = self.severity.color(t);
        Frame::new()
            .fill(t.colors.surface.lerp_to_gamma(color, 0.12))
            .corner_radius(32)
            .inner_margin(egui::Margin::symmetric(9, 4))
            .show(ui, |ui| {
                ui.label(Type::Caption.text(self.label).color(color))
            })
            .response
    }
}

/// A colored dot paired with a text status.
pub struct StatusIndicator<'a> {
    label: &'a str,
    severity: Severity,
}
impl<'a> StatusIndicator<'a> {
    /// Describe the status in words as well as color.
    pub fn new(severity: Severity, label: &'a str) -> Self {
        Self { label, severity }
    }
}
impl Widget for StatusIndicator<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        ui.horizontal(|ui| {
            let (rect, _) = ui.allocate_exact_size(vec2(12., 12.), egui::Sense::hover());
            ui.painter()
                .circle_filled(rect.center(), 4.5, self.severity.color(Theme::current(ui)));
            ui.label(Type::Label.text(self.label));
        })
        .response
    }
}

/// A centered empty collection message with an optional action.
pub struct EmptyState<'a> {
    title: &'a str,
    detail: &'a str,
}
impl<'a> EmptyState<'a> {
    /// Provide a title and a next step.
    pub fn new(title: &'a str, detail: &'a str) -> Self {
        Self { title, detail }
    }
    /// Supply a recovery or creation action.
    pub fn show<R>(self, ui: &mut Ui, action: impl FnOnce(&mut Ui) -> R) -> egui::InnerResponse<R> {
        ui.vertical_centered(|ui| {
            let c = Theme::current(ui).colors;
            ui.add(Lucide::Inbox.size(26.).color(c.secondary));
            ui.label(Type::H3.text(self.title));
            ui.colored_label(c.secondary, self.detail);
            action(ui)
        })
    }
}
impl Widget for EmptyState<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        self.show(ui, |_| ()).response
    }
}
/// A centered failure message with an optional action.
pub struct ErrorState<'a> {
    title: &'a str,
    detail: &'a str,
}
impl<'a> ErrorState<'a> {
    /// Provide a title and a next step.
    pub fn new(title: &'a str, detail: &'a str) -> Self {
        Self { title, detail }
    }
    /// Supply a recovery or creation action.
    pub fn show<R>(self, ui: &mut Ui, action: impl FnOnce(&mut Ui) -> R) -> egui::InnerResponse<R> {
        ui.vertical_centered(|ui| {
            let c = Theme::current(ui).colors;
            ui.add(Lucide::CircleAlert.size(26.).color(c.destructive));
            ui.label(Type::H3.text(self.title));
            ui.colored_label(c.secondary, self.detail);
            action(ui)
        })
    }
}
impl Widget for ErrorState<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        self.show(ui, |_| ()).response
    }
}
