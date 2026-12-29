use super::*;
use crate::scale::{Scale, histogram};
use egui::{Context, Event, Key, Modifiers, PointerButton, Pos2, RawInput, Rect, vec2};

#[test]
fn axis_rounds_outward_and_handles_extreme_ranges() {
    let (bounds, ticks) = Scale::from([0., 69.]).unwrap().ticks(4);
    assert_eq!((bounds.min, bounds.max, ticks), (0., 80., 4));
    let extremes = Scale::from([f64::MIN, f64::MAX]).unwrap();
    assert_eq!(extremes.fraction(0.), 0.5);
    assert_eq!(extremes.fraction(f64::MAX), 1.);
    let constant = Scale::from([7.]).unwrap().expanded();
    assert_eq!(constant.fraction(7.), 0.5);
}

#[test]
fn histogram_includes_final_endpoint_and_ignores_nonfinite_samples() {
    let (_, bins) = histogram(&[0., 1., 2., 3., 4., f64::NAN, f64::INFINITY], 4).unwrap();
    assert_eq!(bins, [1, 1, 1, 2]);
    assert_eq!(histogram(&[5.; 12], 3).unwrap().1, [0, 12, 0]);
    assert!(histogram(&[f64::NAN], 4).is_none());
}

fn frame(ctx: &Context, chart: Chart<'_>, events: Vec<Event>) -> ChartResponse {
    let mut response = None;
    let input = RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(500., 360.))),
        events,
        ..Default::default()
    };
    let output = ctx.run_ui(input, |ui| {
        response = Some(chart.clone().show(ui));
    });
    assert!(!output.shapes.is_empty());
    output.drop_without_applying_deltas();
    response.unwrap()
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
fn every_chart_can_select_the_last_valid_mark_by_keyboard() {
    let layers = [Series::new("A", &[4., -1.]), Series::new("B", &[-4., 3.])];
    let candles = [Candle::new(1., 5., 0., 4.), Candle::new(3., 1., 5., 0.)];
    for (chart, expected) in [
        (Chart::line(&[1., f64::NAN, 3.]), (0, 2, 3.)),
        (Chart::area(&[-2., 2.]), (0, 1, 2.)),
        (Chart::bar(&[0., -4.]), (0, 1, -4.)),
        (Chart::stacked_bar(&layers), (1, 1, 3.)),
        (Chart::pie(&[-1., 2., 0.]), (0, 1, 2.)),
        (Chart::donut(&[0., 4., 2.]), (0, 2, 2.)),
        (Chart::scatter(&[[0., 5.], [f64::NAN, 1.]]), (0, 0, 5.)),
        (Chart::histogram(&[0., 1., 2.], 2), (0, 1, 2.)),
        (Chart::heatmap(&[&[1., 3.], &[6.]]), (1, 0, 6.)),
        (Chart::radar(&[2., 1., 4.]), (0, 2, 4.)),
        (Chart::sparkline(&[5.]), (0, 0, 5.)),
        (Chart::candlestick(&candles), (0, 0, 4.)),
    ] {
        let ctx = Context::default();
        frame(&ctx, chart.clone(), vec![]).response.request_focus();
        let result = frame(&ctx, chart, vec![key(Key::End)]);
        assert!(result.response.changed());
        let item = result.selected.unwrap();
        assert_eq!((item.series, item.index, item.value), expected);
    }
}

#[test]
fn click_and_arrow_navigation_persist_then_clear_selection() {
    let ctx = Context::default();
    let chart = Chart::heatmap(&[&[2., 5.]])
        .row_labels(&["Mon"])
        .labels(&["AM", "PM"]);
    let run = |events| frame(&ctx, chart.clone(), events);
    let point = run(vec![]).response.rect.center() - vec2(75., 0.);
    let hover = run(vec![Event::PointerMoved(point)]);
    assert_eq!(hover.hovered.unwrap().description, "Mon · AM · 2");
    assert!(hover.selected.is_none());
    let click = |pressed| Event::PointerButton {
        pos: point,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    run(vec![click(true)]);
    let selected = run(vec![click(false)]);
    assert!(selected.response.changed());
    assert_eq!(selected.selected.unwrap().index, 0);
    assert_eq!(
        run(vec![Event::PointerGone, key(Key::ArrowRight)])
            .selected
            .unwrap()
            .index,
        1
    );
    assert_eq!(run(vec![]).selected.unwrap().value, 5.);
    assert!(run(vec![key(Key::Escape)]).selected.is_none());
}

#[test]
fn donut_hole_is_not_a_slice() {
    let ctx = Context::default();
    let chart = Chart::donut(&[1., 3.]);
    let rect = frame(&ctx, chart.clone(), vec![]).response.rect.shrink(16.);
    let center = egui::pos2(rect.left() + rect.width() * 0.27, rect.center().y);
    let hover = |pos| frame(&ctx, chart.clone(), vec![Event::PointerMoved(pos)]).hovered;
    assert!(hover(center).is_none());
    assert_eq!(hover(center + vec2(60., -60.)).unwrap().index, 0);
    assert_eq!(hover(center + vec2(-60., 60.)).unwrap().index, 1);
    assert!(
        frame(&ctx, chart.interactive(false), vec![])
            .hovered
            .is_none()
    );
}

#[test]
fn invalid_data_produces_an_empty_state() {
    for chart in [
        Chart::line(&[]),
        Chart::radar(&[1., 2.]),
        Chart::pie(&[0., -1.]),
        Chart::scatter(&[[0., f64::NAN]]),
        Chart::heatmap(&[&[]]),
        Chart::candlestick(&[Candle::new(2., 1., 0., 2.)]),
    ] {
        let ctx = Context::default();
        let out = ctx.run_ui(RawInput::default(), |ui| {
            ui.add(chart.clone());
        });
        assert!(
            out.shapes
                .iter()
                .any(|s| matches!(&s.shape,egui::Shape::Text(t) if t.galley.text()=="No data"))
        );
        out.drop_without_applying_deltas();
    }
}

#[test]
fn removed_items_do_not_regain_selection_on_reload() {
    let ctx = Context::default();
    let chart = Chart::line(&[1., 2.]);
    frame(&ctx, chart.clone(), vec![]).response.request_focus();
    assert!(
        frame(&ctx, chart.clone(), vec![key(Key::End)])
            .selected
            .is_some()
    );
    assert!(frame(&ctx, Chart::line(&[]), vec![]).selected.is_none());
    assert!(frame(&ctx, chart, vec![]).selected.is_none());
}
