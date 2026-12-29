use super::*;
use crate::SelectionMode;
use egui::{
    Context, Event, Key, Modifiers, PointerButton, Pos2, RawInput, Rect, epaint::Shape, vec2,
};

fn records() -> GridModel {
    GridModel::new(
        ["Name", "Count"],
        [
            ["Delta", "10"],
            ["Alpha", "2"],
            ["Beta", "2"],
            ["Gamma", "—"],
        ],
    )
    .numeric_column(1)
}

#[test]
fn numeric_sort_preserves_ties_and_keeps_missing_values_last() {
    let mut model = records();
    model.set_sort(Some((1, SortDirection::Ascending)));
    assert_eq!(model.visible(), [1, 2, 0, 3]);
    model.set_sort(Some((1, SortDirection::Descending)));
    assert_eq!(model.visible(), [0, 1, 2, 3]);
    model.set_sort(None);
    assert_eq!(model.visible(), [0, 1, 2, 3]);
}

#[test]
fn range_uses_view_order_and_filter_preserves_source_selection() {
    let mut model = records();
    model.select(0, SelectionMode::Replace);
    model.set_sort(Some((0, SortDirection::Ascending)));
    model.select(1, SelectionMode::Range);
    assert_eq!(model.selected().iter().copied().collect::<Vec<_>>(), [0, 2]);
    model.set_filter("  ALp ");
    assert_eq!(model.visible(), [1]);
    assert_eq!(model.selected_row(), Some(2));
    model.select(0, SelectionMode::Toggle);
    assert_eq!(model.selected().len(), 3);
    model.set_filter("missing");
    assert!(!model.select(0, SelectionMode::Replace));
    model.replace_rows([["Missing"]]);
    assert_eq!(model.visible(), [0]);
    assert_eq!(model.row(0).unwrap(), ["Missing", ""]);
    assert!(model.selected().is_empty());
}

fn frame(
    ctx: &Context,
    model: &mut GridModel,
    events: Vec<Event>,
    modifiers: Modifiers,
) -> (Vec<(String, Pos2)>, Option<usize>) {
    let mut activation = None;
    let output = ctx.run_ui(
        RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(600., 400.))),
            events: std::iter::once(Event::ModifiersChanged(modifiers))
                .chain(events)
                .collect(),
            ..Default::default()
        },
        |ui| {
            activation = DataGrid::new("test", model).show(ui).activated_row;
        },
    );
    let labels = output
        .shapes
        .iter()
        .filter_map(|s| match &s.shape {
            Shape::Text(t) => Some((t.galley.text().to_owned(), t.pos + vec2(4., 6.))),
            _ => None,
        })
        .collect();
    output.drop_without_applying_deltas();
    (labels, activation)
}

fn click(ctx: &Context, model: &mut GridModel, label: &str, modifiers: Modifiers) {
    let pos = frame(ctx, model, vec![], modifiers)
        .0
        .into_iter()
        .find(|(text, _)| text == label)
        .unwrap()
        .1;
    for pressed in [true, false] {
        frame(
            ctx,
            model,
            vec![
                Event::PointerMoved(pos),
                Event::PointerButton {
                    pos,
                    button: PointerButton::Primary,
                    pressed,
                    modifiers,
                },
            ],
            modifiers,
        );
    }
}

#[test]
fn row_click_and_keyboard_activation_follow_header_sort() {
    let ctx = Context::default();
    let mut model = records();
    click(&ctx, &mut model, "Name", Modifiers::NONE);
    assert_eq!(model.visible(), [1, 2, 0, 3]);
    click(&ctx, &mut model, "Alpha", Modifiers::NONE);
    assert_eq!(model.selected_row(), Some(1));
    let mut press = |key| {
        frame(
            &ctx,
            &mut model,
            vec![Event::Key {
                key,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
            }],
            Modifiers::NONE,
        )
        .1
    };
    press(Key::ArrowDown);
    assert_eq!(press(Key::Enter), Some(2));
    click(&ctx, &mut model, "Gamma", Modifiers::SHIFT);
    assert_eq!(model.selected().len(), 3);
    click(&ctx, &mut model, "Delta", Modifiers::COMMAND);
    assert_eq!(model.selected().len(), 2);
}

#[test]
fn grid_visits_a_bounded_slice_after_scrolling() {
    let ctx = Context::default();
    let mut model = GridModel::new(["Name"], (0..100_000).map(|i| [i.to_string()]));
    let mut rendered = 0;
    ctx.run_ui(RawInput::default(), |ui| {
        let result = DataGrid::new("long", &mut model)
            .height(160.)
            .scroll_offset(300_000.)
            .show(ui);
        assert_eq!(result.matching_rows, 100_000);
        rendered = result.rendered_rows;
    })
    .drop_without_applying_deltas();
    assert!((1..=8).contains(&rendered));
}

#[test]
fn dragging_a_column_boundary_moves_the_next_column() {
    let ctx = Context::default();
    let mut model = records();
    let mut run = |events| {
        frame(&ctx, &mut model, events, Modifiers::NONE)
            .0
            .into_iter()
            .find(|(text, _)| text == "10")
            .unwrap()
            .1
    };
    let initial = run(vec![]);
    let start = initial - vec2(10., 0.);
    let end = start - vec2(55., 0.);
    let button = |pos, pressed| Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    run(vec![Event::PointerMoved(start)]);
    run(vec![button(start, true)]);
    run(vec![Event::PointerMoved(end)]);
    run(vec![button(end, false)]);
    let resized = run(vec![]);
    assert!(resized.x < initial.x - 40., "{initial:?} -> {resized:?}");
}

#[test]
fn empty_filter_can_be_cleared() {
    let ctx = Context::default();
    let mut model = records();
    model.set_filter("no matches");
    let (labels, _) = frame(&ctx, &mut model, vec![], Modifiers::NONE);
    assert!(labels.iter().any(|(text, _)| text == "No matching rows"));
    model.set_filter("");
    click(&ctx, &mut model, "Delta", Modifiers::NONE);
    assert_eq!(model.selected_row(), Some(0));
}

#[test]
fn replacing_rows_invalidates_cached_numeric_values() {
    let mut grid = records();
    grid.set_sort(Some((1, SortDirection::Ascending)));
    grid.replace_rows([["A", "5"], ["B", "30"], ["C", "2"]]);
    assert_eq!(grid.visible(), [2, 0, 1]);
}
