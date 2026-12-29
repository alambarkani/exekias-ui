use egui::{InnerResponse, Popup, PopupCloseBehavior, Response, Tooltip, Ui};

/// Click-anchored content that remains open while editing its controls.
pub struct Popover;
impl Popover {
    /// Toggle with the anchor and dismiss with Escape, an outside click or ui.close().
    pub fn show<R>(
        anchor: &Response,
        contents: impl FnOnce(&mut Ui) -> R,
    ) -> Option<InnerResponse<R>> {
        if !anchor.enabled() {
            return None;
        }
        Popup::from_toggle_button_response(anchor)
            .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
            .gap(6.)
            .show(contents)
    }
}

/// Rich contextual information attached to a target.
pub struct HoverCard;
impl HoverCard {
    /// Show interactive details while hovering the target or its card.
    pub fn show<R>(
        anchor: &Response,
        contents: impl FnOnce(&mut Ui) -> R,
    ) -> Option<InnerResponse<R>> {
        Tooltip::for_enabled(anchor)
            .gap(6.)
            .width(250.)
            .show(contents)
    }
}
