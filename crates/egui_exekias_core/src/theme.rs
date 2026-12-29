use egui::{
    Color32, Context, FontId, Id, Stroke, Style, TextStyle, Ui, UiBuilder, UiStackInfo, Visuals,
};

/// Built-in color schemes.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Scheme {
    /// Neutral dark.
    #[default]
    Obsidian,
    /// Light.
    Porcelain,
    /// Deep blue.
    Midnight,
    /// Neutral grey.
    Graphite,
}

/// Global control sizing.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Density {
    /// Smaller controls.
    Compact,
    /// Standard controls.
    #[default]
    Comfortable,
    /// Larger touch targets.
    Spacious,
}
impl Density {
    /// Multiplier for spacing and control heights.
    pub fn scale(self) -> f32 {
        [0.85, 1., 1.25][self as usize]
    }
}

/// Semantic surface and foreground tokens.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Colors {
    /// Page background.
    pub background: Color32,
    /// Navigation background.
    pub sidebar: Color32,
    /// Card fill.
    pub surface: Color32,
    /// Raised surface.
    pub elevated: Color32,
    /// Highlighted surface.
    pub hover: Color32,
    /// Structural line.
    pub border: Color32,
    /// Body text.
    pub text: Color32,
    /// Supporting text.
    pub secondary: Color32,
    /// Quiet text.
    pub muted: Color32,
    /// Action fill.
    pub primary: Color32,
    /// Pressed action.
    pub pressed: Color32,
    /// Keyboard focus.
    pub focus: Color32,
    /// Destructive action.
    pub destructive: Color32,
    /// Success indicator.
    pub success: Color32,
    /// Warning indicator.
    pub warning: Color32,
    /// Information indicator.
    pub info: Color32,
}
fn rgb(hex: u32) -> Color32 {
    Color32::from_rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}

/// Resolved Exekias style.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Theme {
    /// Base scheme.
    pub scheme: Scheme,
    /// Semantic colors.
    pub colors: Colors,
    /// Default control corner radius.
    pub radius: u8,
    /// Control spacing.
    pub density: Density,
    /// Eliminate motion.
    pub reduced_motion: bool,
    /// Disabled opacity.
    pub disabled_alpha: f32,
}
const KEY: &str = "exekias.theme";
impl Default for Theme {
    fn default() -> Self {
        Self::dark()
    }
}
impl Theme {
    /// Start with Obsidian.
    pub fn dark() -> Self {
        Self::new(Scheme::Obsidian)
    }
    /// Start with Porcelain.
    pub fn light() -> Self {
        Self::new(Scheme::Porcelain)
    }
    /// Resolve a preset.
    pub fn new(scheme: Scheme) -> Self {
        let [
            background,
            sidebar,
            surface,
            elevated,
            hover,
            border,
            text,
            secondary,
            muted,
        ] = match scheme {
            Scheme::Obsidian => [
                0x09090b, 0x101012, 0x18181b, 0x202023, 0x27272a, 0x2e2e33, 0xfafafa, 0xa1a1aa,
                0x92929d,
            ],
            Scheme::Porcelain => [
                0xf7f8fb, 0xffffff, 0xffffff, 0xf1f2f6, 0xe7e9ef, 0xd5d8e0, 0x18181b, 0x50505e,
                0x636373,
            ],
            Scheme::Midnight => [
                0x080f1e, 0x0d1628, 0x111f35, 0x182740, 0x213352, 0x30425e, 0xf1f5ff, 0xb2c3e1,
                0x94aac0,
            ],
            Scheme::Graphite => [
                0x202022, 0x252527, 0x2c2c30, 0x343438, 0x404044, 0x49494e, 0xf7f7f8, 0xc5c5cb,
                0xb0b0b8,
            ],
        }
        .map(rgb);
        let light = scheme == Scheme::Porcelain;
        Self {
            scheme,
            colors: Colors {
                background,
                sidebar,
                surface,
                elevated,
                hover,
                border,
                text,
                secondary,
                muted,
                primary: rgb(0x5658de),
                pressed: rgb(0x4f46e5),
                focus: rgb(if light { 0x4338ca } else { 0xa5b4fc }),
                destructive: rgb(0xce2424),
                success: rgb(if light { 0x15803d } else { 0x22c55e }),
                warning: rgb(if light { 0xa16207 } else { 0xf59e0b }),
                info: rgb(if light { 0x1d4ed8 } else { 0x60a5fa }),
            },
            radius: 6,
            density: Density::default(),
            reduced_motion: false,
            disabled_alpha: 0.5,
        }
    }
    /// Customize action colors.
    pub fn accent(mut self, color: Color32) -> Self {
        self.colors.primary = color;
        self.colors.pressed = color.lerp_to_gamma(Color32::BLACK, 0.15);
        self
    }
    /// Set corner radius in points.
    pub fn radius(mut self, radius: u8) -> Self {
        self.radius = radius;
        self
    }
    /// Resolve the nearest scoped theme or the global default.
    pub fn current(ui: &Ui) -> Self {
        ui.stack()
            .iter()
            .find_map(|s| s.tags().get_downcast::<Self>(KEY).copied())
            .or_else(|| ui.ctx().data(|data| data.get_temp(Id::unique(KEY))))
            .unwrap_or_default()
    }
    /// Set global tokens and synchronize egui visuals.
    pub fn apply(self, ctx: &Context) {
        ctx.set_theme(if self.scheme == Scheme::Porcelain {
            egui::Theme::Light
        } else {
            egui::Theme::Dark
        });
        ctx.data_mut(|d| d.insert_temp(Id::unique(KEY), self));
        ctx.global_style_mut(|s| self.style(s));
    }
    fn style(self, s: &mut Style) {
        let c = self.colors;
        let mut v = if self.scheme == Scheme::Porcelain {
            Visuals::light()
        } else {
            Visuals::dark()
        };
        v.panel_fill = c.background;
        v.window_fill = c.surface;
        v.window_stroke = Stroke::new(1., c.border);
        v.extreme_bg_color = c.background;
        v.text_edit_bg_color = Some(c.sidebar);
        v.faint_bg_color = c.elevated;
        v.weak_text_color = Some(c.secondary);
        v.hyperlink_color = c.focus;
        v.disabled_alpha = self.disabled_alpha;
        v.selection.bg_fill = c.primary.gamma_multiply(0.45);
        v.selection.stroke = Stroke::new(2., c.focus);
        for (widget, fill) in [
            (&mut v.widgets.noninteractive, c.surface),
            (&mut v.widgets.inactive, c.elevated),
            (&mut v.widgets.hovered, c.hover),
            (&mut v.widgets.active, c.hover),
            (&mut v.widgets.open, c.hover),
        ] {
            widget.bg_fill = fill;
            widget.weak_bg_fill = fill;
            widget.fg_stroke.color = c.text;
            widget.bg_stroke = Stroke::new(1., c.border);
            widget.corner_radius = self.radius.into();
        }
        s.visuals = v;
        s.animation_time = if self.reduced_motion { 0. } else { 0.18 };
        s.spacing.item_spacing = egui::vec2(8., 8.) * self.density.scale();
        s.spacing.interact_size = egui::vec2(36., 28.) * self.density.scale();
        for (style, font) in [
            (TextStyle::Body, FontId::proportional(14.)),
            (TextStyle::Button, FontId::proportional(14.)),
            (TextStyle::Heading, FontId::proportional(26.)),
            (TextStyle::Small, FontId::proportional(12.)),
            (TextStyle::Monospace, FontId::monospace(13.)),
        ] {
            s.text_styles.insert(style, font);
        }
    }
}
/// Scope a theme to a subtree.
pub trait ThemeExt {
    /// Apply local tokens and egui styling.
    fn with_theme<R>(
        &mut self,
        theme: Theme,
        contents: impl FnOnce(&mut Ui) -> R,
    ) -> egui::InnerResponse<R>;
}
impl ThemeExt for Ui {
    fn with_theme<R>(
        &mut self,
        theme: Theme,
        contents: impl FnOnce(&mut Ui) -> R,
    ) -> egui::InnerResponse<R> {
        let info = UiStackInfo::default().with_tag_value(KEY, theme);
        self.scope_builder(UiBuilder::new().ui_stack_info(info), |ui| {
            theme.style(ui.style_mut());
            contents(ui)
        })
    }
}

/// Contrast ratio between two opaque sRGB colors, from 1 to 21.
/// Composite translucent colors onto their backgrounds before calling.
pub fn contrast_ratio(a: Color32, b: Color32) -> f32 {
    let luminance = |color| {
        let rgb = egui::Rgba::from(color);
        0.2126 * rgb.r() + 0.7152 * rgb.g() + 0.0722 * rgb.b()
    };
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}
