use crate::Theme;
use egui::{Id, Ui, WidgetText};
pub use egui_dock::{self as dock, DockState, NodeIndex as DockNode};
use std::hash::Hash;

/// Themed workspace with resizable splits and draggable tabs.
pub struct DockSpace<'a, T> {
    state: &'a mut DockState<T>,
    id: &'a str,
    closeable: bool,
    floating: bool,
}
impl<'a, T: Hash + std::fmt::Debug> DockSpace<'a, T> {
    /// Supply a unique workspace ID and stable, unique tab keys.
    pub fn new(id: &'a str, state: &'a mut DockState<T>) -> Self {
        Self {
            id,
            state,
            closeable: true,
            floating: true,
        }
    }
    /// Allow users to close individual tabs and windows.
    pub fn closeable(mut self, enabled: bool) -> Self {
        self.closeable = enabled;
        self
    }
    /// Allow dragging tabs into new egui windows.
    pub fn floating(mut self, enabled: bool) -> Self {
        self.floating = enabled;
        self
    }
    /// Fill the available region. The caller owns pane contents and scrolling.
    pub fn show(
        self,
        ui: &mut Ui,
        title: impl FnMut(&T) -> WidgetText,
        contents: impl FnMut(&mut Ui, &T),
    ) {
        let id = ui.make_persistent_id(self.id);
        let theme = Theme::current(ui);
        let c = theme.colors;
        let mut style = dock::Style::from_egui(ui.style());
        style.tab_bar.height = 34. * theme.density.scale();
        style.tab_bar.bg_fill = c.sidebar;
        style.tab_bar.hline_color = c.border;
        style.tab.tab_body.bg_fill = c.surface;
        style.tab.tab_body.inner_margin = egui::Margin::same(12);
        style.tab.tab_body.stroke = egui::Stroke::new(1., c.border);
        style.tab.inactive.bg_fill = c.sidebar;
        style.tab.inactive.text_color = c.secondary;
        style.tab.hovered.bg_fill = c.hover;
        for tab in [&mut style.tab.active, &mut style.tab.focused] {
            tab.bg_fill = c.surface;
            tab.text_color = c.text;
            tab.outline_color = c.border;
        }
        style.tab.focused.text_color = c.focus;
        dock::DockArea::new(self.state)
            .id(id)
            .style(style)
            .show_close_buttons(self.closeable)
            .show_leaf_close_all_buttons(false)
            .show_inside(
                ui,
                &mut Viewer {
                    id,
                    closeable: self.closeable,
                    floating: self.floating,
                    title,
                    contents,
                    marker: std::marker::PhantomData,
                },
            );
    }
}
struct Viewer<T, F, G> {
    id: Id,
    closeable: bool,
    floating: bool,
    title: F,
    contents: G,
    marker: std::marker::PhantomData<T>,
}
impl<T: Hash + std::fmt::Debug, F: FnMut(&T) -> WidgetText, G: FnMut(&mut Ui, &T)> dock::TabViewer
    for Viewer<T, F, G>
{
    type Tab = T;
    fn id(&mut self, tab: &mut T) -> Id {
        self.id.with(tab)
    }
    fn title(&mut self, tab: &mut T) -> WidgetText {
        (self.title)(tab)
    }
    fn ui(&mut self, ui: &mut Ui, tab: &mut T) {
        (self.contents)(ui, tab)
    }
    fn is_closeable(&self, _: &T) -> bool {
        self.closeable
    }
    fn allowed_in_windows(&self, _: &mut T) -> bool {
        self.floating
    }
    fn scroll_bars(&self, _: &T) -> [bool; 2] {
        [false, false]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn split_panes_only_render_their_active_tabs() {
        let mut state = DockState::new(vec!["Source", "Preview"]);
        state
            .main_surface_mut()
            .split_right(DockNode::root(), 0.65, vec!["Inspector"]);
        let mut seen = Vec::new();
        let ctx = egui::Context::default();
        for active in ["Source", "Preview"] {
            let path = state.find_tab(&active).unwrap();
            state.set_active_tab(path).unwrap();
            ctx.run_ui(Default::default(), |ui| {
                seen.clear();
                DockSpace::new("test", &mut state).show(ui, |t| (*t).into(), |_, t| seen.push(*t));
            })
            .drop_without_applying_deltas();
            assert_eq!(seen.len(), 2);
            assert!(seen.contains(&active) && seen.contains(&"Inspector"));
        }
    }
}
