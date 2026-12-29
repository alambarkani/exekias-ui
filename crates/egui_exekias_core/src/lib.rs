//! Renderer-independent design primitives for Exekias UI.
pub mod motion;
mod theme;
mod typography;
pub use theme::*;
pub use typography::*;

/// Spacing scale in logical points, from XXS to XXXL.
pub const SPACING: [f32; 8] = [2., 4., 8., 12., 16., 24., 32., 48.];

/// Standard heights before density adjustment.
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Size {
    /// 24 points.
    ExtraSmall,
    /// 28 points.
    Small,
    /// 36 points.
    #[default]
    Medium,
    /// 44 points.
    Large,
    /// 52 points.
    ExtraLarge,
}
impl Size {
    /// Resolve a control height.
    pub fn height(self, theme: Theme) -> f32 {
        [24., 28., 36., 44., 52.][self as usize] * theme.density.scale()
    }
}
