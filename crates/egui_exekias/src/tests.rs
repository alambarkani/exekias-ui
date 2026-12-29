use crate::prelude::*;
use egui::{Context, Event, Key, Modifiers, PointerButton, RawInput, Role};

#[test]
fn scoped_theme_is_inherited_and_restored() {
    let ctx = Context::default();
    let global = Theme::new(Scheme::Midnight);
    global.apply(&ctx);
    ctx.run_ui(Default::default(), |ui| {
        assert_eq!(Theme::current(ui), global);
        ui.with_theme(Theme::light(), |ui| {
            ui.horizontal(|ui| {
                assert_eq!(Theme::current(ui), Theme::light());
                assert!(!ui.visuals().dark_mode);
            });
        });
        assert_eq!(Theme::current(ui), global);
    })
    .drop_without_applying_deltas();
}

#[test]
fn checkbox_responds_to_pointer_and_keyboard() {
    let ctx = Context::default();
    let mut checked = false;
    let mut frame = |events: Vec<Event>| {
        let mut result = None;
        ctx.run_ui(
            RawInput {
                events,
                ..Default::default()
            },
            |ui| {
                let r = ui.add(Checkbox::new(&mut checked, "Backups"));
                result = Some((r.rect.center(), checked, r.changed(), r.id));
            },
        )
        .drop_without_applying_deltas();
        result.unwrap()
    };
    let (pos, _, _, id) = frame(vec![]);
    let click = |pressed| Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    frame(vec![Event::PointerMoved(pos), click(true)]);
    let (_, state, changed, _) = frame(vec![click(false)]);
    assert!(state && changed);
    ctx.memory_mut(|m| m.request_focus(id));
    let (_, state, changed, _) = frame(vec![Event::Key {
        key: Key::Space,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    }]);
    assert!(!state && changed);
}

#[test]
fn accessible_actions_and_disabled_loading() {
    let ctx = Context::default();
    ctx.enable_accesskit();
    let out = ctx.run_ui(Default::default(), |ui| {
        let mut on = true;
        ui.add(Switch::new(&mut on).label("Updates"));
        let r = ui.add(Button::new("Save").loading(true));
        assert!(!r.enabled());
    });
    let nodes = &out.platform_output.accesskit_update.as_ref().unwrap().nodes;
    assert!(
        nodes
            .iter()
            .any(|(_, n)| n.role() == Role::Switch && n.label() == Some("Updates"))
    );
    assert!(
        nodes
            .iter()
            .any(|(_, n)| n.role() == Role::Button && n.is_disabled())
    );
    out.drop_without_applying_deltas();
}
#[test]
fn size_scale_matches_control_bounds() {
    egui::__run_test_ui(|ui| {
        for (size, height) in [
            (Size::ExtraSmall, 24.),
            (Size::Small, 28.),
            (Size::Medium, 36.),
            (Size::Large, 44.),
            (Size::ExtraLarge, 52.),
        ] {
            assert_eq!(ui.add(Button::new("Test").size(size)).rect.height(), height);
        }
    });
}

#[test]
fn validation_exposes_errors_and_hints() {
    let ctx = Context::default();
    ctx.enable_accesskit();
    let out = ctx.run_ui(Default::default(), |ui| {
        ui.add(TextInput::new(&mut String::new(), "Name").error("Required"));
        ui.add(
            Field::new(TextInput::new(&mut String::new(), "Email"))
                .description("Work address")
                .error(Some("Invalid address")),
        );
    });
    let nodes = &out.platform_output.accesskit_update.as_ref().unwrap().nodes;
    let mut counts = Vec::new();
    for (_, node) in nodes {
        if node.invalid() == Some(egui::accesskit::Invalid::True) {
            assert!(!node.labelled_by().is_empty());
            for id in node.described_by() {
                assert!(nodes.iter().any(|(key, _)| key == id));
            }
            counts.push(node.described_by().len());
        }
    }
    counts.sort();
    assert_eq!(counts, [1, 2]);
    out.drop_without_applying_deltas();
}
#[test]
fn preset_foregrounds_meet_contrast_targets() {
    for scheme in [
        Scheme::Obsidian,
        Scheme::Porcelain,
        Scheme::Midnight,
        Scheme::Graphite,
    ] {
        let theme = Theme::new(scheme);
        let c = theme.colors;
        for bg in [c.background, c.surface] {
            for fg in [
                c.text,
                c.secondary,
                c.muted,
                c.info,
                c.success,
                c.warning,
                Severity::Error.color(theme),
            ] {
                let ratio = crate::contrast_ratio(fg, bg);
                assert!(ratio >= 4.5, "{scheme:?} {fg:?} on {bg:?}: {ratio}");
            }
            assert!(crate::contrast_ratio(c.focus, bg) >= 3.);
        }
    }
}
