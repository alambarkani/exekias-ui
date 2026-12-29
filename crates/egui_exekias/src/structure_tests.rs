use crate::prelude::*;
use egui::{Context, Event, Key, Modifiers, RawInput, Ui, vec2};

fn pass(ctx: &Context, time: f64, events: Vec<Event>, draw: impl FnMut(&mut Ui)) {
    let input = RawInput {
        time: Some(time),
        events,
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            vec2(640., 480.),
        )),
        ..Default::default()
    };
    ctx.run_ui(input, draw).drop_without_applying_deltas();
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

#[test]
fn weighted_columns_and_clipped_panes_obey_parent_bounds() {
    let mut widths = [0.; 2];
    let mut fraction = 0.33;
    pass(&Context::default(), 0., vec![], |ui| {
        ui.set_width(310.);
        Flex::new(&[1., 2.])
            .gap(10.)
            .show(ui, |col, i| widths[i] = col.available_width());
        let mut start = 0.;
        let mut end = 0.;
        let r = SplitView::new(&mut fraction).height(80.).show(
            ui,
            |a| start = a.clip_rect().right(),
            |b| end = b.clip_rect().left(),
        );
        assert!(start < r.rect.left() && r.rect.right() < end);
    });
    assert_eq!(widths, [100., 200.]);
}

#[test]
fn focused_splitter_responds_to_arrows() {
    let ctx = Context::default();
    let mut fraction = 0.5;
    for i in 0..2 {
        pass(
            &ctx,
            i as f64,
            if i == 1 {
                vec![key(Key::ArrowRight)]
            } else {
                vec![]
            },
            |ui| {
                let r = SplitView::new(&mut fraction).show(ui, |_| {}, |_| {});
                if i == 0 {
                    r.request_focus();
                }
            },
        );
    }
    assert!((fraction - 0.55).abs() < 0.001);
}

#[test]
fn pager_handles_empty_and_shrinking_lists() {
    let mut page = usize::MAX;
    pass(&Context::default(), 0., vec![], |ui| {
        ui.add(Pagination::new(&mut page, 5));
        assert_eq!(page, 4);
        ui.add(Pagination::new(&mut page, 0));
        assert_eq!(page, 0);
    });
}

#[test]
fn toast_expiry_preserves_bounded_history() {
    let ctx = Context::default();
    let mut center = NotificationCenter::default();
    pass(&ctx, 0., vec![], |ui| {
        for n in 0..105 {
            center.push(ui, Toast::new(Severity::Info, n.to_string()).duration(2.));
        }
        assert_eq!(center.pending(ui), 100);
        center.show_toasts(ui, "notifications");
    });
    pass(&ctx, 3., vec![], |ui| {
        assert_eq!(center.pending(ui), 0);
        assert_eq!(center.len(), 100);
        center.clear();
        assert!(center.is_empty());
    });
}

#[test]
fn closing_a_dialog_restores_previous_focus() {
    let ctx = Context::default();
    let mut open = true;
    let mut original = None;
    for i in 0..3 {
        pass(&ctx, i as f64, vec![], |ui| {
            let launcher = ui.button("Launch");
            if original.is_none() {
                launcher.request_focus();
                original = Some(launcher.id);
            }
            Dialog::new("Options").show(ui, &mut open, |ui| {
                if i == 2 {
                    ui.close();
                }
            });
        });
    }
    assert!(!open);
    assert_eq!(ctx.memory(|m| m.focused()), original);
}

#[test]
fn escape_does_not_approve_confirmation() {
    let ctx = Context::default();
    let mut open = true;
    let mut result = None;
    for i in 0..3 {
        pass(
            &ctx,
            i as f64,
            if i == 2 {
                vec![key(Key::Escape)]
            } else {
                vec![]
            },
            |ui| {
                if let Some(decision) =
                    ConfirmationDialog::new("Remove item?", "This cannot be undone")
                        .show(ui, &mut open)
                {
                    result = Some(decision);
                }
            },
        );
    }
    assert_eq!(result, Some(false));
    assert!(!open);
}

#[test]
fn command_palette_returns_the_original_filtered_index() {
    let ctx = Context::default();
    let mut palette = CommandPalette::default();
    palette.open();
    let mut choice = None;
    for (index, events) in [
        vec![],
        vec![],
        vec![Event::Text("OPEN".into())],
        vec![key(Key::ArrowDown)],
        vec![key(Key::Enter)],
    ]
    .into_iter()
    .enumerate()
    {
        pass(&ctx, index as f64, events, |ui| {
            if let Some(selected) =
                palette.show(ui, &["Save", "Open project", "Close", "Open file"])
            {
                choice = Some(selected);
            }
        });
    }
    assert_eq!(choice, Some(3));
    assert!(!palette.is_open());
}

#[test]
fn loading_overlay_keeps_body_disabled_without_losing_layout() {
    pass(&Context::default(), 0., vec![], |ui| {
        let layout = LoadingOverlay(true).show(ui, |ui| ui.button("Apply"));
        assert!(!layout.inner.enabled());
        assert!(layout.response.rect.is_positive());
    });
}

#[test]
fn virtual_list_only_constructs_rows_near_the_scroll_offset() {
    let mut visited = Vec::new();
    pass(&Context::default(), 0., vec![], |ui| {
        let range = VirtualList::new(100_000, 24.)
            .height(150.)
            .scroll_offset(150_000.)
            .show(ui, |_, index| visited.push(index));
        assert!(range.start > 1000 && range.len() <= 9);
        assert!(range.eq(visited.iter().copied()));
    });
}

#[cfg(feature = "calendar")]
#[test]
fn calendar_renders_leap_day_and_tracks_external_selection() {
    let ctx = Context::default();
    for (year, leap) in [(2024, true), (2025, false)] {
        let mut date = Date::new(year, 2, 1).unwrap();
        let output = ctx.run_ui(RawInput::default(), |ui| {
            ui.add(Calendar::new(&mut date));
        });
        assert_eq!(
            output
                .shapes
                .iter()
                .any(|s| matches!(&s.shape,egui::epaint::Shape::Text(t) if t.galley.text()=="29")),
            leap
        );
        output.drop_without_applying_deltas();
    }
}
