//! Frame-rate independent interaction transitions.
use egui::{Context, Id};
/// Feedback, hover, standard, expansion and modal durations in seconds.
pub const DURATIONS: [f32; 5] = [0.08, 0.12, 0.18, 0.25, 0.30];

/// Interpolate a state and immediately settle under reduced motion.
pub fn transition(ctx: &Context, id: Id, on: bool, seconds: f32, reduced: bool) -> f32 {
    if reduced {
        return f32::from(on);
    }
    ctx.animate_bool_with_time(id, on, seconds)
}

/// Damped spring response for a normalized transition.
pub fn spring(t: f32) -> f32 {
    if t >= 1. {
        return 1.;
    }
    let x = 8. * t;
    1. - (-0.75 * x).exp() * (x.cos() + 0.75 * x.sin())
}
