use crate::{
    Chart, Plot, cartesian,
    interaction::{self, ChartItem, ChartResponse, Mark, Target},
    radial,
    scale::label,
};
use egui::{
    Align2, Color32, FontId, Painter, Pos2, Rect, Sense, Stroke, StrokeKind, Ui, pos2, vec2,
};
use egui_exekias_core::{Colors, Theme};

pub(crate) struct Canvas<'a> {
    pub painter: Painter,
    pub rect: Rect,
    pub colors: Colors,
    pub chart: Chart<'a>,
    pub marks: Vec<Mark>,
}

impl Canvas<'_> {
    pub fn color(&self, index: usize) -> Color32 {
        let c = self.colors;
        let defaults = [
            c.focus,
            c.success,
            c.warning,
            c.info,
            c.destructive,
            c.secondary,
        ];
        let palette = if self.chart.palette.is_empty() {
            &defaults[..]
        } else {
            self.chart.palette
        };
        palette[index % palette.len()]
    }
    pub fn label(&self, i: usize) -> String {
        label(self.chart.labels, i)
    }
    pub fn text(&self, pos: Pos2, align: Align2, text: &str) {
        self.painter.text(
            pos,
            align,
            text,
            FontId::proportional(12.),
            self.colors.secondary,
        );
    }
    pub fn line(&self, a: Pos2, b: Pos2, color: Color32) {
        self.painter.line_segment([a, b], Stroke::new(1., color));
    }
    pub fn mark(
        &mut self,
        target: Target,
        series: usize,
        index: usize,
        value: f64,
        description: String,
    ) {
        self.marks.push(Mark {
            target,
            item: ChartItem {
                series,
                index,
                value,
                description,
            },
        });
    }
    pub fn legend(&self, pos: Pos2, index: usize, text: &str, width: f32) {
        self.painter.circle_filled(pos, 4., self.color(index));
        let galley = self.painter.layout(
            text.to_owned(),
            FontId::proportional(12.),
            self.colors.text,
            f32::INFINITY,
        );
        self.painter
            .with_clip_rect(Rect::from_min_size(
                pos + vec2(7., -10.),
                vec2(width.max(1.), 20.),
            ))
            .galley(
                pos + vec2(10., -galley.size().y / 2.),
                galley,
                self.colors.text,
            );
    }
}

pub(crate) fn show(ui: &mut Ui, chart: Chart<'_>) -> ChartResponse {
    let spark = matches!(chart.plot, Plot::Spark(_));
    let height = chart.height.max(if spark {
        if chart.title.is_empty() { 24. } else { 60. }
    } else {
        160.
    });
    let sense = if chart.interactive {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (outer, response) =
        ui.allocate_exact_size(vec2(ui.available_width().max(1.), height), sense);
    let colors = Theme::current(ui).colors;
    let painter = ui.painter_at(outer);
    let mut rect = outer.shrink(if spark { 6. } else { 16. });
    if !spark {
        painter.rect(
            outer,
            10,
            colors.surface,
            Stroke::new(1., colors.border),
            StrokeKind::Inside,
        );
    }
    if !chart.title.is_empty() {
        painter.text(
            rect.left_top(),
            Align2::LEFT_TOP,
            chart.title,
            FontId::proportional(15.),
            colors.text,
        );
        rect.min.y += 28.;
    }
    let mut canvas = Canvas {
        painter,
        rect,
        colors,
        chart,
        marks: Vec::new(),
    };
    if rect.width() >= if spark { 8. } else { 96. } && rect.height() > 0. {
        match canvas.chart.plot {
            Plot::Pie(v) | Plot::Donut(v) => radial::slices(&mut canvas, v),
            Plot::Radar(v) => radial::radar(&mut canvas, v),
            Plot::Heatmap(rows) => cartesian::heatmap(&mut canvas, rows),
            _ => cartesian::draw(&mut canvas),
        }
    }
    if canvas.marks.is_empty() {
        canvas.text(
            pos2(outer.center().x, rect.center().y),
            Align2::CENTER_CENTER,
            if rect.width() < 96. { "…" } else { "No data" },
        );
    }
    interaction::finish(ui, canvas, response)
}
