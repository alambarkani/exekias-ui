//! Dockable 2D scene editor with live transforms and timeline scrubbing.
mod studio;
use egui::{Color32, Pos2, Rect, Stroke, Ui, pos2, vec2};
use egui_exekias::prelude::*;
use egui_exekias_editor::*;
use studio::{LayoutState, Project};

const NAMES: [&str; 3] = ["Helios", "Gaia", "Selene"];
struct Scene {
    layers: [Layer; 3],
    objects: [Transform; 3],
    selected: Option<usize>,
    time: f32,
    keys: [f32; 3],
    camera: Rect,
    graph: NodeGraph,
    curve: Curve,
    gradient: Gradient,
    query: String,
}
impl Default for Scene {
    fn default() -> Self {
        let mut graph = NodeGraph::new(vec![
            GraphNode::new("Time", 0., 0.2),
            GraphNode::new("Orbit", 0.5, 0.6),
            GraphNode::new("Position", 1., 0.2),
        ]);
        graph.toggle_link(0, 1);
        graph.toggle_link(1, 2);
        Self {
            layers: [2, 1, 0].map(|i| Layer::new(i, NAMES[i])),
            objects: [Transform::default(); 3],
            selected: Some(1),
            time: 0.085,
            keys: [0., 0.5, 1.],
            camera: Rect::from_min_max(pos2(0.12, 0.12), pos2(0.88, 0.88)),
            graph,
            curve: Curve::default(),
            gradient: Gradient::new(
                Color32::from_rgb(255, 167, 76),
                Color32::from_rgb(251, 97, 61),
            ),
            query: String::new(),
        }
    }
}
impl Scene {
    fn color_time(&self) -> f32 {
        let mut keys = self.keys;
        keys.sort_by(f32::total_cmp);
        let [start, peak, end] = keys;
        if self.time < peak {
            ((self.time - start) / (peak - start).max(0.001)).clamp(0., 1.)
        } else {
            ((end - self.time) / (end - peak).max(0.001)).clamp(0., 1.)
        }
    }
    fn positions(&self) -> [Pos2; 3] {
        let animated = self.graph.links.contains(&(0, 1)) && self.graph.links.contains(&(1, 2));
        let time = if animated { self.time } else { 0. };
        let phase = self.curve.sample(time).y * std::f32::consts::TAU;
        let sun = pos2(0.42, 0.5);
        let earth = sun + vec2(0.202 * phase.cos(), 0.163 * phase.sin());
        let moon = earth
            + vec2(
                0.097 * (phase * 3. - 1.).cos(),
                0.09 * (phase * 3. - 1.).sin(),
            );
        let mut positions = [sun, earth, moon];
        for (p, t) in positions.iter_mut().zip(self.objects) {
            *p += vec2(t.position[0], t.position[1]) / 100.;
        }
        positions
    }
    fn scene(&mut self, ui: &mut Ui) {
        let (rect, r) = ui.allocate_exact_size(ui.available_size(), egui::Sense::hover());
        let painter = ui.painter_at(rect);
        painter.rect_filled(rect, 6, Color32::from_rgb(12, 14, 26));
        let size = rect.size().max(vec2(1., 1.)) / self.camera.size();
        let screen = |p: Pos2| rect.min + (p - self.camera.min) * size;
        for i in 1..=420 {
            let p = pos2(
                ((i * 379) % 997) as f32 / 997.,
                ((i * i * 23) % 991) as f32 / 991.,
            );
            painter.circle_filled(
                screen(p),
                if i % 5 == 0 { 1.3 } else { 0.7 },
                Color32::from_white_alpha((60 + i % 130) as u8),
            );
        }
        let positions = self.positions();
        let path = (0..=120)
            .map(|n| {
                let t = std::f32::consts::TAU * n as f32 / 120.;
                screen(
                    pos2(0.42, 0.5)
                        + vec2(0.202 * t.cos(), 0.163 * t.sin())
                        + vec2(self.objects[1].position[0], self.objects[1].position[1]) / 100.,
                )
            })
            .collect();
        painter.add(egui::Shape::line(
            path,
            Stroke::new(1., Color32::from_white_alpha(62)),
        ));
        let scale = rect.width().min(rect.height()) / 430.;
        let colors = [
            self.gradient.sample(self.color_time()),
            Color32::from_rgb(85, 167, 235),
            Color32::from_rgb(190, 193, 211),
        ];
        for layer in self.layers.iter().rev().filter(|l| l.visible) {
            let i = layer.id;
            let p = screen(positions[i]);
            let t = &mut self.objects[i];
            let radius = ([46., 22., 9.][i] * scale * t.scale[0].abs()).clamp(3., 100.);
            let color = colors[i];
            if i == 0 {
                for j in 1..=12 {
                    painter.circle_filled(
                        p,
                        radius * (1. + j as f32 * 0.09),
                        color.gamma_multiply(0.045),
                    );
                }
            }
            painter.circle_filled(p, radius, color);
            painter.line_segment(
                [
                    p,
                    p + egui::Vec2::angled(t.rotation[2].to_radians()) * radius,
                ],
                Stroke::new(1.5, Color32::from_black_alpha(80)),
            );
            if self.selected == Some(i) {
                painter.circle_stroke(p, radius + 6., Stroke::new(1.5, Color32::WHITE));
            }
            painter.text(
                p + vec2(0., radius + 14.),
                egui::Align2::CENTER_TOP,
                &layer.name,
                egui::FontId::proportional(13.),
                Color32::WHITE,
            );
            let hit = ui.interact(
                Rect::from_center_size(p, vec2(radius * 2., radius * 2.)).intersect(rect),
                r.id.with(i),
                egui::Sense::click_and_drag(),
            );
            if hit.clicked() || hit.drag_started() {
                self.selected = Some(i);
            }
            if !layer.locked && hit.dragged() {
                let delta = hit.drag_delta() / size * 100.;
                t.position[0] += delta.x;
                t.position[1] += delta.y;
            }
        }
    }
}
impl Project for Scene {
    const NAME: &'static str = "Helios Studio";
    fn layout() -> LayoutState {
        let mut layout = DockState::new(vec!["Hierarchy", "Layers"]);
        let tree = layout.main_surface_mut();
        let [left, main] = tree.split_right(DockNode::root(), 0.215, vec!["Scene", "Graph"]);
        tree.split_below(left, 0.64, vec!["Minimap"]);
        let [center, _] = tree.split_right(main, 0.65, vec!["Inspector", "Gradient"]);
        tree.split_below(center, 0.70, vec!["Timeline", "Curve"]);
        layout.map_tabs(|title| title.to_string())
    }
    fn pane(&mut self, ui: &mut Ui, pane: &str) {
        match pane {
            "Scene" => self.scene(ui),
            "Hierarchy" => {
                let nodes = [0, 1, 2].map(|i| TreeNode::leaf(i, NAMES[i]));
                ui.add(Hierarchy {
                    roots: &nodes,
                    selected: &mut self.selected,
                    filter: &mut self.query,
                });
            }
            "Layers" => {
                ui.add(LayerList {
                    layers: &mut self.layers,
                    selected: &mut self.selected,
                });
            }
            "Minimap" => {
                ui.add(Minimap {
                    points: &self.positions(),
                    viewport: &mut self.camera,
                });
            }
            "Graph" => {
                self.graph.show(ui, ui.available_height());
            }
            "Timeline" => {
                ui.weak(format!("Orbital period   /   Day {:.0}", self.time * 365.));
                ui.add(TimelineEditor {
                    time: &mut self.time,
                    keys: &mut self.keys,
                });
            }
            "Curve" => {
                ScrollArea::vertical().show(ui, |ui| ui.add(CurveEditor(&mut self.curve)));
            }
            "Gradient" => {
                ui.label("Helios color over time");
                ui.add(GradientEditor(&mut self.gradient));
            }
            _ => {
                if let Some(i) = self.selected {
                    let locked = self.layers.iter().any(|l| l.id == i && l.locked);
                    ScrollArea::vertical().show(ui, |ui| {
                        ui.label(Type::H3.text(NAMES[i]));
                        ui.add(Separator);
                        Inspector::new("Transform").show(ui, |ui| {
                            ui.add_enabled(!locked, TransformEdit(&mut self.objects[i]));
                        });
                        ui.weak("2D preview uses position X/Y, rotation Z and uniform scale X.");
                    });
                }
            }
        }
    }
}
fn main() -> eframe::Result {
    studio::run::<Scene>()
}
