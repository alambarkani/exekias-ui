use crate::{Plot, canvas::Canvas, interaction::Target, scale::number};
use egui::{Align2, FontId, Mesh, Pos2, Shape, Stroke, Vec2, pos2, vec2};
use std::f32::consts::{FRAC_PI_2, TAU};

fn direction(angle: f32) -> Vec2 {
    Vec2::angled(angle - FRAC_PI_2)
}

pub(crate) fn arc(center: Pos2, radius: f32, start: f32, end: f32) -> Vec<Pos2> {
    let steps = ((end - start) * radius / 3.).ceil().clamp(2., 512.) as usize;
    (0..=steps)
        .map(|i| center + direction(start + (end - start) * i as f32 / steps as f32) * radius)
        .collect()
}

pub(crate) fn slices(c: &mut Canvas<'_>, values: &[f64]) {
    let valid = values
        .iter()
        .enumerate()
        .filter(|(_, v)| v.is_finite() && **v > 0.);
    let max = valid.clone().map(|(_, v)| *v).fold(0., f64::max);
    if max == 0. {
        return;
    }
    let sum = valid.clone().map(|(_, v)| v / max).sum::<f64>();
    let n = valid.clone().count();
    let legend = c.rect.width() > 235. && n as f32 * 21. <= c.rect.height();
    let width = if legend {
        c.rect.width() * 0.54
    } else {
        c.rect.width()
    };
    let center = pos2(c.rect.left() + width / 2., c.rect.center().y);
    let outer = width.min(c.rect.height()) * 0.46;
    let inner = if matches!(c.chart.plot, Plot::Donut(_)) {
        outer * 0.62
    } else {
        0.
    };
    let mut accumulated = 0.;
    for (ordinal, (i, &value)) in valid.enumerate() {
        let fraction = value / max / sum;
        let start = TAU * accumulated as f32;
        accumulated += fraction;
        let end = TAU * accumulated as f32;
        let gap = if n > 1 {
            (1.5 / outer).min((end - start) * 0.2)
        } else {
            0.
        };
        let mut mesh = Mesh::default();
        for (k, p) in arc(center, outer, start + gap / 2., end - gap / 2.)
            .into_iter()
            .enumerate()
        {
            mesh.colored_vertex(p, c.color(i));
            mesh.colored_vertex(center + (p - center) * (inner / outer), c.color(i));
            if k > 0 {
                let b = 2 * k as u32;
                mesh.add_triangle(b - 2, b - 1, b);
                mesh.add_triangle(b, b - 1, b + 1);
            }
        }
        c.painter.add(Shape::mesh(mesh));
        let name = c.label(i);
        let percent = format!("{:.1}%", 100. * fraction);
        if legend {
            let step = (c.rect.height() / n as f32).min(32.);
            let y = center.y + (ordinal as f32 - (n - 1) as f32 / 2.) * step;
            let x = c.rect.left() + width + 9.;
            c.legend(pos2(x, y), i, &name, c.rect.right() - x - 54.);
            c.text(pos2(c.rect.right(), y), Align2::RIGHT_CENTER, &percent);
        }
        c.mark(
            Target::Sector {
                center,
                inner,
                outer,
                start,
                end,
            },
            0,
            i,
            value,
            format!("{name} · {} ({percent})", number(value)),
        );
    }
    let total = sum * max;
    if inner > 24. && total.is_finite() {
        let text = number(total);
        let size = (inner * 2.4 / text.len() as f32).clamp(10., 22.);
        c.painter.text(
            center - vec2(0., 7.),
            Align2::CENTER_CENTER,
            text,
            FontId::proportional(size),
            c.colors.text,
        );
        c.text(center + vec2(0., 12.), Align2::CENTER_CENTER, "Total");
    }
}

pub(crate) fn radar(c: &mut Canvas<'_>, values: &[f64]) {
    let count = values.len();
    if count < 3 || values.iter().any(|v| !v.is_finite() || *v < 0.) {
        return;
    }
    let max = values.iter().copied().fold(0., f64::max);
    let center = c.rect.center();
    let radius = ((c.rect.width() - 96.).min(c.rect.height() - 36.) / 2.).max(6.);
    let ray = |i: usize| direction(TAU * i as f32 / count as f32);
    if c.chart.grid {
        for ring in 1..=4 {
            let points = (0..count)
                .map(|i| center + ray(i) * radius * ring as f32 / 4.)
                .collect();
            c.painter
                .add(Shape::closed_line(points, Stroke::new(1., c.colors.border)));
        }
    }
    let mut points = Vec::with_capacity(count);
    for (i, &v) in values.iter().enumerate() {
        let end = center + ray(i) * radius;
        c.line(center, end, c.colors.border);
        let label = c.label(i);
        c.text(end + ray(i) * 12., Align2::CENTER_CENTER, &label);
        let point = center + ray(i) * radius * if max > 0. { (v / max) as f32 } else { 0. };
        points.push(point);
        c.mark(
            Target::Point(point),
            0,
            i,
            v,
            format!("{label} · {}", number(v)),
        );
    }
    let color = c.color(0);
    let mut fill = Mesh::default();
    fill.colored_vertex(center, color.gamma_multiply(0.24));
    for (i, &p) in points.iter().enumerate() {
        fill.colored_vertex(p, color.gamma_multiply(0.24));
        fill.add_triangle(0, (i + 1) as u32, ((i + 1) % count + 1) as u32);
    }
    c.painter.add(Shape::mesh(fill));
    for &p in &points {
        c.painter.circle_filled(p, 3.5, color);
    }
    c.painter
        .add(Shape::closed_line(points, Stroke::new(2., color)));
}
