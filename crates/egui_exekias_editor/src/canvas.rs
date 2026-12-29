use egui::{Key, Pos2, Rect, Response, Sense, Stroke, StrokeKind, Ui, Vec2, pos2, vec2};
use egui_exekias::Theme;

pub fn panel(ui: &mut Ui, height: f32) -> (Rect, Response) {
    let (rect, r) = ui.allocate_exact_size(
        vec2(ui.available_width().max(1.), height.max(48.)),
        Sense::click_and_drag(),
    );
    let c = Theme::current(ui).colors;
    ui.painter().rect(
        rect,
        6,
        c.sidebar,
        Stroke::new(1., c.border),
        StrokeKind::Inside,
    );
    (rect, r)
}
pub fn fraction(point: Pos2, rect: Rect) -> Pos2 {
    let p = (point - rect.min) / rect.size().max(Vec2::splat(1.));
    pos2(p.x.clamp(0., 1.), p.y.clamp(0., 1.))
}
pub fn arrows(r: &Response) -> Vec2 {
    if !r.enabled() || !r.has_focus() {
        return Vec2::ZERO;
    }
    r.ctx.input(|i| {
        let pressed = |k| f32::from(i.key_pressed(k));
        vec2(
            pressed(Key::ArrowRight) - pressed(Key::ArrowLeft),
            pressed(Key::ArrowDown) - pressed(Key::ArrowUp),
        )
    })
}
pub fn handle(ui: &Ui, id: egui::Id, point: Pos2, label: &str) -> Response {
    let r = ui
        .interact(
            Rect::from_center_size(point, Vec2::splat(18.)),
            id,
            Sense::click_and_drag(),
        )
        .on_hover_text(label);
    if r.clicked() || r.drag_started() {
        r.request_focus();
    }
    let c = Theme::current(ui).colors;
    ui.painter().circle(
        point,
        5.,
        if r.has_focus() || r.hovered() {
            c.text
        } else {
            c.focus
        },
        Stroke::new(1., c.surface),
    );
    r
}
