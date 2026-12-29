use super::*;
use egui::{
    Color32, Context, Event, Key, Modifiers, PointerButton, Pos2, RawInput, Rect, Ui, pos2, vec2,
};

fn pass(ctx: &Context, events: Vec<Event>, mut draw: impl FnMut(&mut Ui)) {
    ctx.run_ui(
        RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(480., 260.))),
            events,
            ..Default::default()
        },
        |ui| draw(ui),
    )
    .drop_without_applying_deltas();
}
fn key(key: Key) -> Event {
    Event::Key {
        key,
        pressed: true,
        physical_key: None,
        repeat: false,
        modifiers: Modifiers::NONE,
    }
}
fn button(pos: Pos2, pressed: bool) -> Event {
    Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    }
}
fn drag(ctx: &Context, start: Pos2, end: Pos2, mut draw: impl FnMut(&mut Ui)) {
    for events in [
        vec![],
        vec![Event::PointerMoved(start), button(start, true)],
        vec![Event::PointerMoved(end)],
        vec![button(end, false)],
    ] {
        pass(ctx, events, &mut draw);
    }
}
#[test]
fn console_submits_and_recalls_in_app_commands() {
    let ctx = Context::default();
    let mut console = Console::default();
    let mut result = None;
    let mut run = |events| {
        pass(&ctx, events, |ui| {
            if let Some(line) = console.show(ui) {
                result = Some(line);
            }
        });
        result.take()
    };
    run(vec![]);
    let pos = pos2(50., 238.);
    run(vec![Event::PointerMoved(pos), button(pos, true)]);
    run(vec![button(pos, false)]);
    run(vec![Event::Text("  stats ".into())]);
    assert_eq!(run(vec![key(Key::Enter)]).as_deref(), Some("stats"));
    run(vec![key(Key::ArrowUp)]);
    assert_eq!(run(vec![key(Key::Enter)]).as_deref(), Some("stats"));
}
#[test]
fn graph_ports_toggle_connections_and_nodes_stay_in_bounds() {
    let mut graph = NodeGraph::new(vec![
        GraphNode::new("A", 0., 0.),
        GraphNode::new("B", 1., 0.),
    ]);
    let ctx = Context::default();
    assert!(!graph.toggle_link(0, 0));
    assert!(!graph.toggle_link(1, 2));
    let mut draw = |ui: &mut Ui| {
        graph.show(ui, 200.);
    };
    for p in [pos2(130., 37.), pos2(350., 37.)] {
        drag(&ctx, p, p, &mut draw);
    }
    assert_eq!(graph.links, [(0, 1)]);
    assert!(graph.toggle_link(0, 1));
    assert!(graph.links.is_empty());
    drag(&ctx, pos2(64., 36.), pos2(670., 360.), |ui| {
        graph.show(ui, 200.);
    });
    assert_eq!(graph.nodes[0].position, pos2(1., 1.));
}
#[test]
fn timeline_scrubbing_and_key_dragging_are_independent() {
    let ctx = Context::default();
    let mut time = 0.;
    let mut keys = [0.5];
    drag(&ctx, pos2(70., 35.), pos2(130., 35.), |ui| {
        ui.add(TimelineEditor {
            time: &mut time,
            keys: &mut keys,
        });
    });
    assert!((time - 0.25).abs() < 0.03);
    let before = time;
    drag(&ctx, pos2(240., 57.), pos2(355., 57.), |ui| {
        ui.add(TimelineEditor {
            time: &mut time,
            keys: &mut keys,
        });
    });
    assert!((keys[0] - 0.75).abs() < 0.03);
    assert_eq!(time, before);
}
#[test]
fn minimap_drag_preserves_size_and_clamps_to_scene() {
    let mut viewport = Rect::from_min_max(Pos2::ZERO, pos2(0.5, 0.5));
    drag(
        &Context::default(),
        pos2(110., 60.),
        pos2(600., 340.),
        |ui| {
            ui.add(Minimap {
                points: &[],
                viewport: &mut viewport,
            });
        },
    );
    assert_eq!(viewport.max, pos2(1., 1.));
    assert_eq!(viewport.size(), vec2(0.5, 0.5));
}
#[test]
fn curve_endpoints_are_fixed_and_drag_changes_shape() {
    let mut curve = Curve::default();
    let before = curve.sample(0.5);
    drag(
        &Context::default(),
        pos2(173., 173.),
        pos2(200., 80.),
        |ui| {
            ui.add(CurveEditor(&mut curve));
        },
    );
    assert_ne!(curve.sample(0.5), before);
    assert_eq!(curve.sample(-1.), Pos2::ZERO);
    assert_eq!(curve.sample(2.), pos2(1., 1.));
}
#[test]
fn gradient_rejects_invalid_offsets_and_sorts_insertions() {
    let mut gradient = Gradient::new(Color32::BLACK, Color32::WHITE);
    for offset in [-1., 0., 1., f32::NAN] {
        assert!(!gradient.insert(offset, Color32::BLUE));
    }
    assert!(gradient.insert(0.75, Color32::GREEN));
    assert!(gradient.insert(0.25, Color32::RED));
    assert!(!gradient.insert(0.25, Color32::WHITE));
    assert_eq!(gradient.sample(0.25), Color32::RED);
    assert_eq!(gradient.sample(0.75), Color32::GREEN);
    assert_eq!(gradient.stops().len(), 4);
}
#[test]
fn disabled_widgets_leave_the_scene_unchanged() {
    let mut time = 0.5;
    drag(&Context::default(), pos2(70., 35.), pos2(400., 35.), |ui| {
        ui.add_enabled(
            false,
            TimelineEditor {
                time: &mut time,
                keys: &mut [],
            },
        );
    });
    assert_eq!(time, 0.5);
}
