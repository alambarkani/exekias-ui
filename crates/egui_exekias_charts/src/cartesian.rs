use crate::{
    Candle, Plot, Series,
    canvas::Canvas,
    interaction::Target,
    scale::{Scale, histogram, label, number},
};
use egui::{Align2, Pos2, Rect, Shape, Stroke, pos2, vec2};

struct Axes {
    rect: Rect,
    y: Scale,
}
impl Axes {
    fn new(canvas: &Canvas<'_>, domain: Scale) -> Self {
        let mut rect = canvas.rect;
        let mut y = domain.expanded();
        if !matches!(canvas.chart.plot, Plot::Spark(_)) {
            rect.min.x += if rect.width() > 265. { 52. } else { 36. };
            rect.max.x -= 13.;
            rect.min.y += 8.;
            rect.max.y -= 24.;
            let ticks;
            (y, ticks) = y.ticks(if rect.height() > 120. { 4 } else { 2 });
            for i in 0..=ticks {
                let t = i as f64 / ticks as f64;
                let pos = pos2(rect.left(), rect.bottom() - t as f32 * rect.height());
                if canvas.chart.grid {
                    canvas.line(pos, pos2(rect.right(), pos.y), canvas.colors.border);
                }
                canvas.text(
                    pos - vec2(9., 0.),
                    Align2::RIGHT_CENTER,
                    &number(
                        if y.min < 0. && y.max > 0. && (y.fraction(0.) - t).abs() < 1e-12 {
                            0.
                        } else {
                            y.value(t)
                        },
                    ),
                );
            }
            if y.min <= 0. && y.max >= 0. {
                let baseline = rect.bottom() - rect.height() * y.fraction(0.) as f32;
                canvas.line(
                    pos2(rect.left(), baseline),
                    pos2(rect.right(), baseline),
                    canvas.colors.muted,
                );
            }
        }
        Self { rect, y }
    }
    fn y(&self, value: f64) -> f32 {
        self.rect.bottom() - self.rect.height() * self.y.fraction(value) as f32
    }
    fn x(&self, t: f64) -> f32 {
        self.rect.left() + self.rect.width() * t as f32
    }
    fn slot(&self, i: usize, n: usize) -> f32 {
        self.x((i as f64 + 0.5) / n as f64)
    }
    fn caption(&self, c: &Canvas<'_>, x: f32, i: usize, n: usize) {
        let limit = (self.rect.width() / 37.).max(1.) as usize;
        if i.is_multiple_of(n.div_ceil(limit)) {
            c.text(
                pos2(x, self.rect.bottom() + 10.),
                Align2::CENTER_TOP,
                &c.label(i),
            );
        }
    }
    fn numeric_x(&self, c: &Canvas<'_>, scale: Scale) {
        let ticks = if self.rect.width() > 320. { 4 } else { 2 };
        for i in 0..=ticks {
            let t = i as f64 / ticks as f64;
            c.text(
                pos2(self.x(t), self.rect.bottom() + 10.),
                Align2::CENTER_TOP,
                &number(scale.value(t)),
            );
        }
    }
}

pub(crate) fn draw(c: &mut Canvas<'_>) {
    match c.chart.plot {
        Plot::Line(values) | Plot::Area(values) | Plot::Spark(values) => trend(c, values),
        Plot::Bar(values) => bars(c, &[Series::new("", values)]),
        Plot::Stack(layers) => bars(c, layers),
        Plot::Scatter(points) => scatter(c, points),
        Plot::Histogram(samples, bins) => distribution(c, samples, bins),
        Plot::Candles(values) => candlesticks(c, values),
        _ => unreachable!(),
    }
}

fn trend(c: &mut Canvas<'_>, values: &[f64]) {
    let Some(range) = Scale::from(values.iter().copied()) else {
        return;
    };
    let area = matches!(c.chart.plot, Plot::Area(_));
    let spark = matches!(c.chart.plot, Plot::Spark(_));
    let axes = Axes::new(c, if area { range.zero() } else { range });
    let color = c.color(0);
    let mut previous: Option<Pos2> = None;
    let n = values.len();
    for (i, &v) in values.iter().enumerate() {
        let x = axes.x(if n == 1 {
            0.5
        } else {
            i as f64 / (n - 1) as f64
        });
        if !spark {
            axes.caption(c, x, i, n);
        }
        if !v.is_finite() {
            previous = None;
            continue;
        }
        let point = pos2(x, axes.y(v));
        if let Some(left) = previous {
            if area {
                let y = axes.y(0.);
                let base = pos2(left.x, y);
                let end = pos2(x, y);
                let fill = color.gamma_multiply(0.23);
                let polygon = |vertices| {
                    c.painter
                        .add(Shape::convex_polygon(vertices, fill, Stroke::NONE))
                };
                if (left.y - y) * (point.y - y) < 0. {
                    let mid = left.lerp(point, (y - left.y) / (point.y - left.y));
                    polygon(vec![base, left, mid]);
                    polygon(vec![mid, point, end]);
                } else {
                    polygon(vec![base, left, point, end]);
                }
            }
            c.painter.line_segment(
                [left, point],
                Stroke::new(if spark { 1.8 } else { 2.5 }, color),
            );
        }
        if (!spark && n < 42)
            || (previous.is_none() && values.get(i + 1).is_none_or(|next| !next.is_finite()))
            || (spark && i == n - 1)
        {
            c.painter.circle_filled(point, 3.5, color);
        }
        c.mark(
            Target::Point(point),
            0,
            i,
            v,
            format!("{} · {}", c.label(i), number(v)),
        );
        previous = Some(point);
    }
}

fn bars(c: &mut Canvas<'_>, layers: &[Series<'_>]) {
    let count = layers.iter().map(|s| s.values.len()).max().unwrap_or(0);
    if count == 0 {
        return;
    }
    let mut totals = vec![[0., 0.]; count];
    let mut segments = Vec::new();
    for (series, layer) in layers.iter().enumerate() {
        for (index, &value) in layer.values.iter().enumerate() {
            if !value.is_finite() {
                continue;
            }
            let base = &mut totals[index][usize::from(value < 0.)];
            let top = *base + value;
            if top.is_finite() {
                segments.push((index, series, *base, top, value));
                *base = top;
            }
        }
    }
    if segments.is_empty() {
        return;
    }
    if layers.len() > 1 {
        let width = c.rect.width() / layers.len() as f32;
        for (i, layer) in layers.iter().enumerate() {
            c.legend(
                c.rect.left_top() + vec2(6. + width * i as f32, 8.),
                i,
                layer.name,
                width - 14.,
            );
        }
        c.rect.min.y += 26.;
    }
    let axes = Axes::new(c, Scale::from(totals.into_iter().flatten()).unwrap());
    let width = (axes.rect.width() / count as f32 * 0.65).min(64.);
    for i in 0..count {
        axes.caption(c, axes.slot(i, count), i, count);
    }
    for (i, series, base, top, v) in segments {
        let x = axes.slot(i, count);
        let rect = column(x, width, axes.y(base), axes.y(top));
        c.painter
            .rect_filled(rect, if layers.len() > 1 { 1 } else { 3 }, c.color(series));
        let name = layers[series].name;
        let text = if name.is_empty() {
            c.label(i)
        } else {
            format!("{} · {name}", c.label(i))
        };
        c.mark(
            Target::Cell(rect),
            series,
            i,
            v,
            format!("{text} · {}", number(v)),
        );
    }
}

fn column(x: f32, width: f32, a: f32, b: f32) -> Rect {
    Rect::from_center_size(pos2(x, (a + b) / 2.), vec2(width, (a - b).abs().max(1.)))
}

fn scatter(c: &mut Canvas<'_>, points: &[[f64; 2]]) {
    let valid = points
        .iter()
        .enumerate()
        .filter(|(_, p)| p[0].is_finite() && p[1].is_finite());
    let Some(x) = Scale::from(valid.clone().map(|(_, p)| p[0])) else {
        return;
    };
    let x = x.expanded();
    let axes = Axes::new(c, Scale::from(valid.clone().map(|(_, p)| p[1])).unwrap());
    axes.numeric_x(c, x);
    for (i, &[a, b]) in valid {
        let pos = pos2(axes.x(x.fraction(a)), axes.y(b));
        c.painter
            .circle_filled(pos, 4.5, c.color(0).gamma_multiply(0.86));
        c.mark(
            Target::Point(pos),
            0,
            i,
            b,
            format!("{} · ({}, {})", c.label(i), number(a), number(b)),
        );
    }
}

fn distribution(c: &mut Canvas<'_>, samples: &[f64], count: usize) {
    let Some((domain, bins)) = histogram(samples, count) else {
        return;
    };
    let axes = Axes::new(
        c,
        Scale {
            min: 0.,
            max: *bins.iter().max().unwrap() as f64,
        },
    );
    axes.numeric_x(c, domain);
    let width = axes.rect.width() / count as f32;
    for (i, freq) in bins.into_iter().enumerate() {
        let rect = column(
            axes.slot(i, count),
            (width - 2.).max(width * 0.7),
            axes.y(0.),
            axes.y(freq as f64),
        );
        if freq > 0 {
            c.painter.rect_filled(rect, 1, c.color(0));
        }
        let bound = |j: usize| number(domain.value(j as f64 / count as f64));
        let end = if i + 1 == count { "]" } else { ")" };
        c.mark(
            Target::Cell(rect),
            0,
            i,
            freq as f64,
            format!("[{}, {}{end} · {freq}", bound(i), bound(i + 1)),
        );
    }
}

fn candlesticks(c: &mut Canvas<'_>, values: &[Candle]) {
    let Some(domain) = Scale::from(
        values
            .iter()
            .filter(|v| v.valid())
            .flat_map(|v| [v.low, v.high]),
    ) else {
        return;
    };
    let axes = Axes::new(c, domain);
    let width = (axes.rect.width() / values.len() as f32 * 0.55).min(36.);
    for (i, v) in values.iter().enumerate() {
        let x = axes.slot(i, values.len());
        axes.caption(c, x, i, values.len());
        if !v.valid() {
            continue;
        }
        let color = if v.close >= v.open {
            c.colors.success
        } else {
            c.colors.destructive
        };
        c.line(pos2(x, axes.y(v.high)), pos2(x, axes.y(v.low)), color);
        c.painter
            .rect_filled(column(x, width, axes.y(v.open), axes.y(v.close)), 1, color);
        c.mark(
            Target::Cell(column(x, width, axes.y(v.low), axes.y(v.high))),
            0,
            i,
            v.close,
            format!(
                "{} · O {}  H {}  L {}  C {}",
                c.label(i),
                number(v.open),
                number(v.high),
                number(v.low),
                number(v.close)
            ),
        );
    }
}

pub(crate) fn heatmap(c: &mut Canvas<'_>, rows: &[&[f64]]) {
    let Some(range) = Scale::from(rows.iter().flat_map(|r| r.iter().copied())) else {
        return;
    };
    let count = rows.iter().map(|r| r.len()).max().unwrap();
    let start = c.rect.min + vec2(43., 0.);
    let width = (c.rect.width() - 43.) / count as f32;
    let height = (c.rect.height() - 26.) / rows.len() as f32;
    let spacing = vec2(width, height);
    let gap = width.min(height).min(15.) * 0.12;
    for i in 0..count {
        if i.is_multiple_of((40. / width).ceil() as usize) {
            c.text(
                pos2(start.x + width * (i as f32 + 0.5), c.rect.bottom() - 8.),
                Align2::CENTER_CENTER,
                &c.label(i),
            );
        }
    }
    for (j, row) in rows.iter().enumerate() {
        let name = label(c.chart.rows, j);
        let y = start.y + (j as f32 + 0.5) * height;
        if j.is_multiple_of((16. / height).ceil() as usize) {
            c.text(pos2(start.x - 8., y), Align2::RIGHT_CENTER, &name);
        }
        for (i, &v) in row.iter().enumerate() {
            if !v.is_finite() {
                continue;
            }
            let rect = Rect::from_center_size(pos2(start.x + width * (i as f32 + 0.5), y), spacing)
                .shrink(gap);
            let t = range.fraction(v) as f32;
            c.painter.rect_filled(
                rect,
                3,
                c.colors.surface.lerp_to_gamma(c.color(0), 0.12 + 0.88 * t),
            );
            c.mark(
                Target::Cell(rect),
                j,
                i,
                v,
                format!("{name} · {} · {}", c.label(i), number(v)),
            );
        }
    }
}
