use super::*;
use egui::{Context, Event, Key, Modifiers, PointerButton, Pos2, RawInput, Rect, Ui, vec2};

fn pass(ctx: &Context, events: Vec<Event>, draw: impl FnMut(&mut Ui)) {
    ctx.run_ui(
        RawInput {
            events,
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(500., 300.))),
            ..Default::default()
        },
        draw,
    )
    .drop_without_applying_deltas();
}

#[test]
fn history_is_bounded_and_no_op_preserves_redo() {
    let mut h = History::new(0, 2);
    for value in 1..=3 {
        assert!(h.commit(value));
    }
    assert!(h.undo() && h.undo());
    assert!(!h.undo());
    assert_eq!(*h.current(), 1);
    assert!(!h.commit(1));
    assert!(h.redo());
    assert_eq!(*h.current(), 2);
    assert!(h.edit(|n| *n += 10));
    assert!(!h.can_redo());
    h.reset(0);
    assert!(!h.can_undo() && !h.can_redo());
    let mut disabled = History::new("before", 0);
    disabled.commit("after");
    assert!(!disabled.undo());
    assert_eq!(*disabled.current(), "after");
}

#[test]
fn selection_handles_reordering_hidden_anchors_and_deletion() {
    let mut s = Selection::default();
    s.select(&["a", "b", "c"], 0, SelectionMode::Replace);
    s.select(&["b", "a", "c"], 2, SelectionMode::Range);
    assert_eq!(s.items().iter().copied().collect::<Vec<_>>(), ["a", "c"]);
    s.select(&["c", "b"], 1, SelectionMode::Range);
    assert_eq!(s.items().len(), 1);
    assert_eq!(s.primary(), Some(&"b"));
    s.retain(|&id| id != "b");
    assert!(s.primary().is_none());
    assert!(!s.select(&[], 2, SelectionMode::Replace));
}
#[test]
fn localization_resolves_parents_then_fallback_and_formats_once() {
    let mut catalog = Messages::new("en");
    catalog.add("en", [("save", "Save"), ("close", "Close")]);
    catalog.add("el", [("save", "Αποθήκευση"), ("count", "{n} από {all}")]);
    catalog.add("el-GR", [("ok", "Εντάξει")]);
    let lang = catalog.language("EL_gr");
    assert_eq!(lang.text("ok"), "Εντάξει");
    assert_eq!(lang.text("save"), "Αποθήκευση");
    assert_eq!(lang.text("close"), "Close");
    assert_eq!(lang.text("unknown"), "unknown");
    assert_eq!(
        lang.format("count", &[("n", "{all}"), ("all", "5")]),
        "{all} από 5"
    );
    assert_eq!(lang.format("count", &[("n", "2")]), "2 από {all}");
}
#[test]
fn breakpoints_are_inclusive_at_each_boundary() {
    let b = Breakpoints::default();
    assert_eq!(b.classify(599.9), WidthClass::Compact);
    assert_eq!(b.classify(600.), WidthClass::Medium);
    assert_eq!(b.classify(900.), WidthClass::Wide);
    pass(&Context::default(), vec![], |ui| {
        assert_eq!(b.current(ui), WidthClass::Compact)
    });
}
fn key(modifiers: Modifiers, repeat: bool) -> Event {
    Event::Key {
        key: Key::Z,
        pressed: true,
        physical_key: None,
        repeat,
        modifiers,
    }
}
#[test]
fn shortcuts_distinguish_shift_ignore_repeat_and_consume_only_once() {
    let ctx = Context::default();
    let undo = Shortcut::command(Key::Z);
    let redo = Shortcut::new(Modifiers::COMMAND | Modifiers::SHIFT, Key::Z);
    pass(
        &ctx,
        vec![
            key(Modifiers::COMMAND | Modifiers::SHIFT, false),
            key(Modifiers::COMMAND, true),
        ],
        |ui| {
            assert!(!undo.consume(ui));
            assert!(redo.consume(ui));
            assert!(!redo.consume(ui));
        },
    );
}
#[test]
fn focused_editor_keeps_its_own_shortcuts() {
    let ctx = Context::default();
    let mut text = String::new();
    for i in 0..2 {
        pass(&ctx, vec![], |ui| {
            ui.text_edit_singleline(&mut text).request_focus();
        });
        if i == 1 {
            pass(&ctx, vec![key(Modifiers::COMMAND, false)], |ui| {
                assert!(!Shortcut::command(Key::Z).consume(ui));
                assert!(Shortcut::command(Key::Z).while_editing(true).consume(ui));
            });
        }
    }
}
#[test]
fn clipboard_events_only_reach_the_focused_control() {
    let ctx = Context::default();
    pass(&ctx, vec![], |ui| {
        let _ = ui.button("A");
        ui.button("B").request_focus();
    });
    pass(
        &ctx,
        vec![Event::Paste("Δ".into()), Event::Copy, Event::Cut],
        |ui| {
            let a = ui.button("A");
            let b = ui.button("B");
            assert_eq!(Clipboard::take(&a), None);
            assert_eq!(Clipboard::take(&b), Some(ClipboardEvent::Paste("Δ".into())));
            assert_eq!(Clipboard::take(&b), Some(ClipboardEvent::Copy));
            assert_eq!(Clipboard::take(&b), Some(ClipboardEvent::Cut));
            assert_eq!(Clipboard::take(&b), None);
        },
    );
}
#[test]
fn typed_drag_delivers_exactly_one_payload_on_release() {
    let ctx = Context::default();
    let mut source = Pos2::ZERO;
    let mut dest = Pos2::ZERO;
    let mut received = Vec::new();
    let button = |pos, pressed| Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    for step in 0..6 {
        let events = match step {
            1 => vec![Event::PointerMoved(source), button(source, true)],
            2 => vec![Event::PointerMoved(source + vec2(25., 0.))],
            3 => vec![Event::PointerMoved(dest)],
            4 => vec![button(dest, false)],
            _ => vec![],
        };
        pass(&ctx, events, |ui| {
            source = drag_source(ui, "task", 42u32, |ui| {
                ui.add(egui::Label::new("Drag").selectable(false));
            })
            .response
            .rect
            .center();
            let (zone, item) = drop_zone::<u32, _>(ui, |ui| {
                ui.set_min_size(vec2(140., 80.));
            });
            dest = zone.response.rect.center();
            if let Some(value) = item {
                received.push((step, *value));
            }
        });
    }
    assert_eq!(received, [(4, 42)]);
}
#[cfg(all(feature = "docking", feature = "serde"))]
#[test]
fn layout_rejects_stale_unknown_and_duplicate_panels() {
    use crate::DockState;
    let initial = || DockState::new(vec!["Source".to_owned(), "Log".to_owned()]);
    for (name, version, tabs) in [
        ("ide", 0, vec!["Log"]),
        ("other", 1, vec!["Source"]),
        ("ide", 1, vec!["Old"]),
        ("ide", 1, vec!["Log", "Log"]),
        ("ide", 1, vec![]),
    ] {
        let saved = SavedLayout::capture(
            name,
            version,
            &DockState::new(tabs.into_iter().map(str::to_owned).collect()),
        );
        let restored = saved.restore("ide", 1, initial());
        assert_eq!(
            restored
                .iter_all_tabs()
                .map(|(_, tab)| tab.as_str())
                .collect::<Vec<_>>(),
            ["Source", "Log"]
        );
    }
}
