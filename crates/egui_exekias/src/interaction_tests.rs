use crate::prelude::*;
use egui::{Context, Event, Key, Modifiers, OutputCommand, RawInput, Response, Ui};

fn frame(
    ctx: &Context,
    events: Vec<Event>,
    mut render: impl FnMut(&mut Ui) -> Response,
) -> (Response, Vec<OutputCommand>) {
    let mut response = None;
    let mut output = ctx.run_ui(
        RawInput {
            events,
            ..Default::default()
        },
        |ui| {
            ui.set_width(300.);
            response = Some(render(ui));
        },
    );
    let commands = std::mem::take(&mut output.platform_output.commands);
    output.drop_without_applying_deltas();
    (response.unwrap(), commands)
}
fn key(key: Key) -> Event {
    Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    }
}
fn focused_input(
    ctx: &Context,
    events: Vec<Event>,
    mut render: impl FnMut(&mut Ui) -> Response,
) -> (Response, Vec<OutputCommand>) {
    let (r, _) = frame(ctx, vec![], &mut render);
    r.request_focus();
    frame(ctx, events, render)
}

#[test]
fn keyboard_activates_toggle_and_copy() {
    let ctx = Context::default();
    let mut selected = false;
    let (r, _) = focused_input(&ctx, vec![key(Key::Space)], |ui| {
        ui.add(ToggleButton::new(&mut selected, "Pin"))
    });
    assert!(r.changed() && selected);
    let (_, commands) = focused_input(&ctx, vec![key(Key::Enter)], |ui| {
        ui.add(CopyButton::new("Copy", "Exekias"))
    });
    assert!(
        commands
            .iter()
            .any(|command| matches!(command,OutputCommand::CopyText(text) if text=="Exekias"))
    );
}

#[test]
fn otp_paste_filters_separators_before_applying_limit() {
    let mut code = String::new();
    let (r, _) = focused_input(
        &Context::default(),
        vec![Event::Paste("01-2α34 567".into())],
        |ui| ui.add(OtpInput::new(&mut code, "Code")),
    );
    assert!(r.changed());
    assert_eq!(code, "012345");
}

#[test]
fn tag_enter_commits_trimmed_values_once() {
    let mut tags = Vec::new();
    for _ in 0..2 {
        let mut draft = "  egui  ".to_string();
        focused_input(&Context::default(), vec![key(Key::Enter)], |ui| {
            ui.add(TagInput::new(&mut tags, &mut draft, "Tags"))
        });
    }
    assert_eq!(tags, ["egui"]);
}

#[test]
fn search_escape_clears_the_bound_query() {
    let mut query = String::from("Iris");
    let (r, _) = focused_input(&Context::default(), vec![key(Key::Escape)], |ui| {
        ui.add(SearchInput::new(&mut query, "Filter"))
    });
    assert!(query.is_empty() && r.changed());
}

#[test]
fn range_constraints_are_reported_and_respect_disabled_state() {
    let ctx = Context::default();
    let mut values = [-1., 200.];
    let (r, _) = frame(&ctx, vec![], |ui| {
        ui.add_enabled(false, RangeSlider::new(&mut values, 0.0..=100.0))
    });
    assert!(!r.changed());
    assert_eq!(values, [-1., 200.]);
    let (r, _) = frame(&ctx, vec![], |ui| {
        ui.add(RangeSlider::new(&mut values, 0.0..=100.0))
    });
    assert!(r.changed());
    assert_eq!(values, [0., 100.]);
}

#[test]
fn validation_preserves_first_failure_per_field() {
    let mut v = Validation::default();
    v.required("name", " ")
        .check("name", false, "Too short")
        .required("city", "Athens");
    assert!(!v.is_valid());
    assert_eq!(v.error("name"), Some("This field is required"));
    assert_eq!(v.error("city"), None);
    assert!(Validation::default().required("name", "Iris").is_valid());
}

#[test]
fn time_clamps_both_components() {
    let mut time = [25, 90];
    let (r, _) = frame(&Context::default(), vec![], |ui| {
        ui.add(TimePicker::new(&mut time, "Reminder"))
    });
    assert!(r.changed());
    assert_eq!(time, [23, 59]);
}

#[test]
fn dragging_past_the_other_handle_stops_at_the_boundary() {
    let ctx = Context::default();
    let mut values = [20., 75.];
    let mut render = |ui: &mut Ui| ui.add(RangeSlider::new(&mut values, 0.0..=100.0));
    let (r, _) = frame(&ctx, vec![], &mut render);
    let point = |t: f32| {
        egui::pos2(
            r.rect.left() + 9. + t * (r.rect.width() - 18.),
            r.rect.top() + 37.,
        )
    };
    let start = point(0.2);
    let end = point(0.95);
    let button = |pos, pressed| Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    frame(
        &ctx,
        vec![Event::PointerMoved(start), button(start, true)],
        &mut render,
    );
    frame(&ctx, vec![Event::PointerMoved(end)], &mut render);
    frame(&ctx, vec![button(end, false)], &mut render);
    assert_eq!(values, [75., 75.]);
}

#[test]
fn combobox_filters_and_accepts_the_first_match_with_enter() {
    let ctx = Context::default();
    let mut index = 0;
    let mut render = |ui: &mut Ui| {
        ui.add(ComboBox::new(
            &mut index,
            "Project",
            &["Iris", "Hermes", "Apollo"],
        ))
    };
    focused_input(&ctx, vec![key(Key::Space)], &mut render);
    frame(&ctx, vec![], &mut render);
    frame(&ctx, vec![Event::Text("pOL".into())], &mut render);
    let (r, _) = frame(&ctx, vec![key(Key::Enter)], &mut render);
    assert_eq!(index, 2);
    assert!(r.changed());
}
