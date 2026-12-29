use crate::canvas::Canvas;
use egui::{Key, Pos2, Rect, Response, Role, Stroke, StrokeKind, Ui, WidgetInfo};
use std::f32::consts::{FRAC_PI_2, TAU};

/// A source datum or a computed histogram bin.
#[derive(Clone, Debug, PartialEq)]
pub struct ChartItem {
    /// Layer in a stack or heatmap row. Zero for other charts.
    pub series: usize,
    /// Original sample, category, column or bin index.
    pub index: usize,
    /// Plotted value, y coordinate, bin count or closing price.
    pub value: f64,
    /// Human-readable tooltip including the category or interval.
    pub description: String,
}
/// Interaction details for this frame.
pub struct ChartResponse {
    /// Native response. Changed when the user selects or clears a mark.
    pub response: Response,
    /// Datum under the pointer.
    pub hovered: Option<ChartItem>,
    /// Current selection retained in temporary egui state.
    pub selected: Option<ChartItem>,
}
pub(crate) struct Mark {
    pub target: Target,
    pub item: ChartItem,
}
pub(crate) enum Target {
    Point(Pos2),
    Cell(Rect),
    Sector {
        center: Pos2,
        inner: f32,
        outer: f32,
        start: f32,
        end: f32,
    },
}
impl Target {
    fn distance(&self, p: Pos2) -> Option<f32> {
        match *self {
            Self::Point(point) => {
                let d = point.distance(p);
                (d <= 14.).then_some(d)
            }
            Self::Cell(rect) => rect.contains(p).then_some(0.),
            Self::Sector {
                center,
                inner,
                outer,
                start,
                end,
            } => {
                let delta = p - center;
                let angle = (delta.angle() + FRAC_PI_2).rem_euclid(TAU);
                ((inner..=outer).contains(&delta.length()) && (start..end).contains(&angle))
                    .then_some(0.)
            }
        }
    }
    fn highlight(&self, canvas: &Canvas<'_>) {
        let stroke = Stroke::new(2., canvas.colors.text);
        match *self {
            Self::Point(p) => {
                canvas.painter.circle_stroke(p, 6., stroke);
            }
            Self::Cell(r) => {
                canvas.painter.rect_stroke(r, 2, stroke, StrokeKind::Inside);
            }
            Self::Sector {
                center,
                outer,
                start,
                end,
                ..
            } => {
                canvas.painter.add(egui::Shape::line(
                    crate::radial::arc(center, outer + 3., start, end),
                    stroke,
                ));
            }
        }
    }
}

pub(crate) fn finish(ui: &Ui, canvas: Canvas<'_>, mut response: Response) -> ChartResponse {
    let marks = &canvas.marks;
    let enabled = canvas.chart.interactive && response.enabled() && !marks.is_empty();
    let hovered = if enabled {
        response.hover_pos().and_then(|p| {
            marks
                .iter()
                .enumerate()
                .filter_map(|(i, m)| m.target.distance(p).map(|d| (i, d)))
                .min_by(|a, b| a.1.total_cmp(&b.1))
                .map(|(i, _)| i)
        })
    } else {
        None
    };
    let id = response.id.with("selection");
    let previous = ui.data(|d| d.get_temp::<(usize, usize)>(id));
    let mut selected = previous.and_then(|key| {
        marks
            .iter()
            .position(|m| (m.item.series, m.item.index) == key)
    });
    if previous.is_some() && selected.is_none() && marks.is_empty() {
        ui.data_mut(|d| d.remove::<(usize, usize)>(id));
    }
    if enabled {
        if response.clicked_by(egui::PointerButton::Primary) {
            selected = hovered;
            response.request_focus();
        }
        if (response.has_focus() || response.lost_focus())
            && ui.input(|input| input.key_pressed(Key::Escape))
        {
            selected = None;
        } else if response.has_focus() {
            ui.input(|input| {
                let last = marks.len() - 1;
                if input.key_pressed(Key::ArrowRight) || input.key_pressed(Key::ArrowDown) {
                    selected = Some(selected.map_or(0, |i| (i + 1).min(last)));
                } else if input.key_pressed(Key::ArrowLeft) || input.key_pressed(Key::ArrowUp) {
                    selected = Some(selected.map_or(last, |i| i.saturating_sub(1)));
                } else if input.key_pressed(Key::Home)
                    || input.key_pressed(Key::Enter)
                    || input.key_pressed(Key::Space)
                {
                    selected = Some(0);
                } else if input.key_pressed(Key::End) {
                    selected = Some(last);
                }
            });
        }
        let current = selected.map(|i| (marks[i].item.series, marks[i].item.index));
        if current != previous {
            ui.data_mut(|d| {
                if let Some(key) = current {
                    d.insert_temp(id, key);
                } else {
                    d.remove::<(usize, usize)>(id)
                }
            });
            response.mark_changed();
        }
        if response.has_focus() {
            canvas.painter.rect_stroke(
                response.rect,
                9,
                Stroke::new(2., canvas.colors.focus),
                StrokeKind::Inside,
            );
        }
        if let Some(i) = hovered {
            marks[i].target.highlight(&canvas);
            response
                .clone()
                .on_hover_text_at_pointer(&marks[i].item.description);
        }
        if let Some(i) = selected.filter(|&index| Some(index) != hovered) {
            marks[i].target.highlight(&canvas);
            let text = &marks[i].item.description;
            let pos = response.rect.right_top() + egui::vec2(-8., 8.);
            let font = egui::FontId::proportional(12.);
            let galley = canvas.painter.layout(
                text.clone(),
                font,
                canvas.colors.text,
                (response.rect.width() - 20.).max(1.),
            );
            let rect = Rect::from_min_size(pos - egui::vec2(galley.size().x, 0.), galley.size());
            canvas
                .painter
                .rect_filled(rect.expand(4.), 4, canvas.colors.elevated);
            canvas.painter.galley(rect.min, galley, canvas.colors.text);
        }
    }
    let item = |i: usize| marks[i].item.clone();
    let selected = selected.map(item);
    let title = if canvas.chart.title.is_empty() {
        "Chart"
    } else {
        canvas.chart.title
    };
    let label = selected.as_ref().map_or_else(
        || format!("{title}, {} items", marks.len()),
        |m| format!("{title}, {}", m.description),
    );
    response.widget_info(|| WidgetInfo::labeled(Role::GraphicsObject, ui.is_enabled(), &label));
    ChartResponse {
        response,
        hovered: hovered.map(item),
        selected,
    }
}
