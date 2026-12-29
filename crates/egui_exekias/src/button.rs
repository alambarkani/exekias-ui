use crate::{Size, Theme, Type, focus, icons::Lucide, motion};
use egui::{
    Color32, Rect, Response, Role, Sense, Stroke, StrokeKind, TextStyle, TextWrapMode, Ui, Vec2,
    Widget, WidgetInfo, WidgetText, vec2,
};

/// Button emphasis.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Variant {
    /// Main action.
    #[default]
    Primary,
    /// Neutral filled.
    Secondary,
    /// Border only.
    Outline,
    /// Hover fill only.
    Ghost,
    /// Irreversible action.
    Destructive,
    /// Inline action.
    Link,
}

/// An action with optional leading icon.
#[must_use]
pub struct Button<'a> {
    label: &'a str,
    icon: Option<Lucide>,
    icon_only: bool,
    variant: Variant,
    size: Size,
    loading: bool,
    background: Option<Color32>,
    radius: Option<u8>,
    padding: Option<Vec2>,
}
impl<'a> Button<'a> {
    /// Construct a primary action.
    pub fn new(label: &'a str) -> Self {
        Self {
            label,
            icon: None,
            icon_only: false,
            variant: Variant::Primary,
            size: Size::Medium,
            loading: false,
            background: None,
            radius: None,
            padding: None,
        }
    }
    /// Choose an emphasis.
    pub fn variant(mut self, v: Variant) -> Self {
        self.variant = v;
        self
    }
    /// Set the control size.
    pub fn size(mut self, s: Size) -> Self {
        self.size = s;
        self
    }
    /// Add a leading icon.
    pub fn icon(mut self, i: Lucide) -> Self {
        self.icon = Some(i);
        self
    }
    /// Replace the icon with a progress indicator and prevent activation.
    pub fn loading(mut self, on: bool) -> Self {
        self.loading = on;
        self
    }
    /// Override the resting fill.
    pub fn background(mut self, color: Color32) -> Self {
        self.background = Some(color);
        self
    }
    /// Override corner radius.
    pub fn radius(mut self, radius: u8) -> Self {
        self.radius = Some(radius);
        self
    }
    /// Minimum horizontal and vertical insets.
    pub fn padding(mut self, padding: impl Into<Vec2>) -> Self {
        self.padding = Some(padding.into());
        self
    }
    fn paint(self, ui: &mut Ui) -> Response {
        let theme = Theme::current(ui);
        let c = theme.colors;
        let height = self.size.height(theme);
        let icon_size = (height * 0.48).clamp(14., 22.);
        let padding = self.padding.unwrap_or(vec2(height * 0.44, 0.));
        let label = if self.icon_only { "" } else { self.label };
        let galley = WidgetText::from(Type::Button.text(label)).into_galley(
            ui,
            Some(TextWrapMode::Extend),
            f32::INFINITY,
            TextStyle::Button,
        );
        let leading = if self.icon.is_some() || self.loading {
            icon_size + if self.icon_only { 0. } else { 8. }
        } else {
            0.
        };
        let content = galley.size().x + leading;
        let width = if self.icon_only {
            height
        } else {
            content + padding.x * 2.
        };
        let (rect, r) = ui.allocate_exact_size(
            vec2(width, height.max(galley.size().y + padding.y * 2.)),
            Sense::click(),
        );
        r.widget_info(|| WidgetInfo::labeled(Role::Button, ui.is_enabled(), self.label));
        let hover = motion::transition(
            ui.ctx(),
            r.id.with("hover"),
            r.hovered(),
            0.12,
            theme.reduced_motion,
        );
        let down = r.is_pointer_button_down_on();
        let radius = self.radius.unwrap_or(theme.radius);
        let fill = self.background.unwrap_or(match self.variant {
            Variant::Primary => c.primary,
            Variant::Secondary => c.elevated,
            Variant::Destructive => c.destructive,
            _ => Color32::TRANSPARENT,
        });
        let filled = fill != Color32::TRANSPARENT;
        let target = if !filled {
            c.hover
        } else if down && fill == c.primary {
            c.pressed
        } else {
            fill.lerp_to_gamma(
                if down { Color32::BLACK } else { Color32::WHITE },
                if down { 0.18 } else { 0.04 },
            )
        };
        let bg = fill.lerp_to_gamma(target, if down { 1. } else { hover });
        let fg = if !filled {
            if self.variant == Variant::Link {
                c.focus
            } else {
                c.text
            }
        } else if crate::contrast_ratio(bg, Color32::BLACK)
            >= crate::contrast_ratio(bg, Color32::WHITE)
        {
            Color32::BLACK
        } else {
            Color32::WHITE
        };
        let border = if self.variant == Variant::Outline {
            Stroke::new(1., c.secondary)
        } else {
            Stroke::NONE
        };
        let shape = if down && !theme.reduced_motion {
            rect.shrink(1.)
        } else {
            rect
        };
        ui.painter()
            .rect(shape, radius, bg, border, StrokeKind::Inside);
        focus(ui, &r, rect, radius, theme);
        let start = rect.center() - vec2(content * 0.5, 0.);
        let bounds =
            Rect::from_center_size(start + vec2(icon_size * 0.5, 0.), Vec2::splat(icon_size));
        if self.loading {
            if theme.reduced_motion {
                ui.painter()
                    .circle_stroke(bounds.center(), icon_size * 0.4, Stroke::new(2., fg));
            } else {
                egui::Spinner::new().color(fg).paint_at(ui, bounds);
            }
        } else if let Some(icon) = self.icon {
            icon.size(icon_size).color(fg).image().paint_at(ui, bounds);
        }
        if !self.icon_only {
            ui.painter().galley_with_override_text_color(
                start + vec2(leading, -galley.size().y * 0.5),
                galley,
                fg,
            );
        }
        if self.icon_only {
            r.on_hover_text(self.label)
        } else {
            r
        }
    }
}
impl Widget for Button<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        if self.loading {
            ui.scope(|ui| {
                ui.disable();
                self.paint(ui)
            })
            .inner
        } else {
            self.paint(ui)
        }
    }
}
/// A square button with an accessible name and tooltip.
#[must_use]
pub struct IconButton<'a>(Button<'a>);
impl<'a> IconButton<'a> {
    /// Provide a pictogram and an accessible action name.
    pub fn new(icon: Lucide, label: &'a str) -> Self {
        let mut button = Button::new(label).icon(icon).variant(Variant::Ghost);
        button.icon_only = true;
        Self(button)
    }
    /// Set emphasis.
    pub fn variant(mut self, v: Variant) -> Self {
        self.0 = self.0.variant(v);
        self
    }
    /// Set size.
    pub fn size(mut self, s: Size) -> Self {
        self.0 = self.0.size(s);
        self
    }
    /// Show progress.
    pub fn loading(mut self, on: bool) -> Self {
        self.0 = self.0.loading(on);
        self
    }
}
impl Widget for IconButton<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        self.0.ui(ui)
    }
}
/// Action shortcuts.
pub trait ButtonExt {
    /// Add a primary action.
    fn primary_button(&mut self, label: &str) -> Response;
}
impl ButtonExt for Ui {
    fn primary_button(&mut self, label: &str) -> Response {
        self.add(Button::new(label))
    }
}
