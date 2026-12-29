use egui::{FontId, RichText};

/// Install the bundled faces ahead of egui's fallback fonts.
#[cfg(feature = "fonts")]
pub fn install_fonts(ctx: &egui::Context) {
    use egui::{FontData, FontDefinitions, FontFamily};
    let mut fonts = FontDefinitions::default();
    for (family, name, bytes) in [
        (
            FontFamily::Proportional,
            "Inter",
            include_bytes!("../fonts/Inter.ttf").as_slice(),
        ),
        (
            FontFamily::Monospace,
            "JetBrains Mono",
            include_bytes!("../fonts/JetBrainsMono.ttf").as_slice(),
        ),
    ] {
        fonts
            .font_data
            .insert(name.into(), FontData::from_static(bytes).into());
        fonts
            .families
            .entry(family)
            .or_default()
            .insert(0, name.into());
    }
    ctx.set_fonts(fonts);
}

/// Semantic text styles.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Type {
    /// Display title.
    Display,
    /// Page title.
    H1,
    /// Section heading.
    H2,
    /// Subsection heading.
    H3,
    /// Reading text.
    Body,
    /// Control text.
    Button,
    /// Form label.
    Label,
    /// Secondary information.
    Caption,
    /// Monospace snippet.
    Code,
}
impl Type {
    /// Create text with the corresponding size and variable font weight.
    pub fn text(self, value: impl Into<String>) -> RichText {
        let (size, weight) = [
            (32., 700.),
            (26., 600.),
            (22., 600.),
            (18., 600.),
            (14., 400.),
            (14., 500.),
            (13., 500.),
            (12., 400.),
            (13., 400.),
        ][self as usize];
        let font = if self == Self::Code {
            FontId::monospace(size)
        } else {
            FontId::proportional(size)
        };
        RichText::new(value).font(font).variation(b"wght", weight)
    }
}
