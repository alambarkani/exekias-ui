/// Available width in logical points classified by a pair of thresholds.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum WidthClass {
    /// Below the first threshold.
    Compact,
    /// At or above the first threshold and below the second.
    Medium,
    /// At or above the second threshold.
    Wide,
}
/// Configurable container breakpoints. Defaults are 600 and 900 points.
#[derive(Debug, Clone, Copy)]
pub struct Breakpoints {
    medium: f32,
    wide: f32,
}
impl Default for Breakpoints {
    fn default() -> Self {
        Self::new(600., 900.)
    }
}
impl Breakpoints {
    /// Clamp negative widths to zero and keep thresholds ordered.
    pub fn new(medium: f32, wide: f32) -> Self {
        let medium = medium.max(0.);
        Self {
            medium,
            wide: wide.max(medium),
        }
    }
    /// Classify a measured width.
    pub fn classify(self, width: f32) -> WidthClass {
        if width >= self.wide {
            WidthClass::Wide
        } else if width >= self.medium {
            WidthClass::Medium
        } else {
            WidthClass::Compact
        }
    }
    /// Classify the current container rather than the full viewport.
    pub fn current(self, ui: &egui::Ui) -> WidthClass {
        self.classify(ui.available_width())
    }
}
