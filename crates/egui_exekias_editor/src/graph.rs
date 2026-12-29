use crate::canvas::{arrows, fraction, panel};
use egui::{
    Align2, FontId, Pos2, Rect, Response, Sense, Stroke, StrokeKind, Ui, Widget, pos2, vec2,
};
use egui_exekias::Theme;

/// Graph node with normalized layout coordinates.
#[derive(Debug, Clone)]
pub struct GraphNode {
    /// Display title.
    pub title: String,
    /// Top-left position as a fraction of the available movement area.
    pub position: Pos2,
}
impl GraphNode {
    /// Create a node at normalized coordinates.
    pub fn new(title: impl Into<String>, x: f32, y: f32) -> Self {
        Self {
            title: title.into(),
            position: pos2(x, y),
        }
    }
}

/// Directed graph. Node indices remain stable while dragging.
#[derive(Default, Debug, Clone)]
pub struct NodeGraph {
    /// Nodes in paint order.
    pub nodes: Vec<GraphNode>,
    /// Directed pairs of node indices.
    pub links: Vec<(usize, usize)>,
    /// Active node.
    pub selected: Option<usize>,
    source: Option<usize>,
}
impl NodeGraph {
    /// Create a graph without connections.
    pub fn new(nodes: Vec<GraphNode>) -> Self {
        Self {
            nodes,
            ..Default::default()
        }
    }
    /// Add a connection or remove it if already present. Reject self-links and missing nodes.
    pub fn toggle_link(&mut self, a: usize, b: usize) -> bool {
        if a == b || a.max(b) >= self.nodes.len() {
            return false;
        }
        if let Some(i) = self.links.iter().position(|&pair| pair == (a, b)) {
            self.links.remove(i);
        } else {
            self.links.push((a, b));
        }
        true
    }
    /// Drag nodes. Choose an output on the right, then an input on the left to toggle a link.
    pub fn show(&mut self, ui: &mut Ui, height: f32) -> Response {
        let (outer, mut r) = panel(ui, height);
        let c = Theme::current(ui).colors;
        let painter = ui.painter_at(outer);
        for x in (12..outer.width() as usize).step_by(22) {
            for y in (12..outer.height() as usize).step_by(22) {
                painter.circle_filled(outer.min + vec2(x as f32, y as f32), 1., c.border);
            }
        }
        let size = vec2((outer.width() * 0.26).clamp(58., 114.), 42.);
        let travel = (outer.size() - size - vec2(32., 32.)).max(vec2(1., 1.));
        let rect =
            |p: Pos2| Rect::from_min_size(outer.min + vec2(16., 16.) + travel * p.to_vec2(), size);
        for &(a, b) in &self.links {
            if let (Some(a), Some(b)) = (self.nodes.get(a), self.nodes.get(b)) {
                let start = rect(a.position).right_center();
                let end = rect(b.position).left_center();
                let dx = vec2((end.x - start.x).abs().max(60.) * 0.5, 0.);
                painter.add(egui::epaint::CubicBezierShape::from_points_stroke(
                    [start, start + dx, end - dx, end],
                    false,
                    egui::Color32::TRANSPARENT,
                    Stroke::new(2., c.focus),
                ));
            }
        }
        let mut connection = None;
        if r.clicked() {
            self.source = None;
            self.selected = None;
            r.mark_changed();
        }
        for (i, node) in self.nodes.iter_mut().enumerate() {
            let id = r.id.with(i);
            let area = rect(node.position);
            let body = ui
                .interact(area, id, Sense::click_and_drag())
                .on_hover_text(&node.title);
            if body.clicked() || body.drag_started() {
                body.request_focus();
                self.selected = Some(i);
                r.mark_changed();
            }
            let delta = body.drag_delta() + arrows(&body) * 3.;
            if delta != egui::Vec2::ZERO {
                node.position = (node.position + delta / travel).clamp(Pos2::ZERO, pos2(1., 1.));
                r.mark_changed();
            }
            let border = if self.selected == Some(i) || body.has_focus() {
                c.focus
            } else {
                c.border
            };
            painter.rect(
                area,
                6,
                c.elevated,
                Stroke::new(1.5, border),
                StrokeKind::Inside,
            );
            painter.with_clip_rect(area.shrink(6.)).text(
                area.center(),
                Align2::CENTER_CENTER,
                &node.title,
                FontId::proportional(13.),
                c.text,
            );
            for (output, p) in [(false, area.left_center()), (true, area.right_center())] {
                let port = ui
                    .interact(
                        Rect::from_center_size(p, vec2(18., 18.)),
                        id.with(output),
                        Sense::click(),
                    )
                    .on_hover_text(if output {
                        "Start connection"
                    } else {
                        "Toggle connection"
                    });
                let active =
                    port.hovered() || port.has_focus() || (output && self.source == Some(i));
                painter.circle_filled(p, 5., if active { c.warning } else { c.focus });
                if port.clicked() {
                    if output {
                        self.source = Some(i);
                    } else if let Some(a) = self.source.take() {
                        connection = Some((a, i));
                    }
                }
            }
        }
        if let Some((a, b)) = connection
            && self.toggle_link(a, b)
        {
            r.mark_changed();
        }
        if let Some(node) = self.source.and_then(|i| self.nodes.get(i))
            && let Some(p) = r.ctx.pointer_hover_pos()
        {
            painter.line_segment(
                [rect(node.position).right_center(), p],
                Stroke::new(1., c.warning),
            );
        }
        if r.changed() {
            ui.ctx().request_repaint();
        }
        r
    }
}

/// Overview of normalized points and a movable normalized viewport.
pub struct Minimap<'a> {
    /// Scene markers.
    pub points: &'a [Pos2],
    /// Normalized visible bounds.
    pub viewport: &'a mut Rect,
}
impl Widget for Minimap<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let (outer, mut r) = panel(ui, 144.);
        let map = outer.shrink(7.);
        let c = Theme::current(ui).colors;
        let screen = |p: Pos2| map.min + map.size() * p.to_vec2();
        for &p in self.points {
            ui.painter_at(map).circle_filled(screen(p), 3., c.secondary);
        }
        if r.clicked() || r.drag_started() {
            r.request_focus();
        }
        let step = arrows(&r);
        let mut center = self.viewport.center() + step * 0.02;
        if (r.clicked() || r.dragged())
            && let Some(p) = r.interact_pointer_pos()
        {
            center = fraction(p, map);
        }
        if r.clicked() || r.dragged() || step != egui::Vec2::ZERO {
            let size = self.viewport.size().clamp(vec2(0.01, 0.01), vec2(1., 1.));
            let center = center.clamp((size / 2.).to_pos2(), pos2(1., 1.) - size / 2.);
            let next = Rect::from_center_size(center, size);
            if *self.viewport != next {
                *self.viewport = next;
                r.mark_changed();
            }
        }
        let window = Rect::from_min_max(screen(self.viewport.min), screen(self.viewport.max));
        ui.painter_at(map).rect(
            window,
            2,
            c.focus.gamma_multiply(0.16),
            Stroke::new(2., c.focus),
            StrokeKind::Inside,
        );
        r
    }
}
