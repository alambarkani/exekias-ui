//! Interactive egui charts using the current Exekias theme.
//! ```
//! use egui_exekias_charts::Chart;
//! egui::__run_test_ui(|ui| {
//!     let result = Chart::line(&[12., 17., 14.]).labels(&["Jan", "Feb", "Mar"])
//!         .title("Visitors").show(ui);
//!     if let Some(item) = result.selected { ui.label(item.description); }
//! });
//! ```
mod canvas;
mod cartesian;
mod interaction;
mod radial;
mod scale;
#[cfg(test)]
mod tests;

use egui::{Color32, Response, Ui, Widget};
pub use interaction::{ChartItem, ChartResponse};

/// A named layer of a stacked bar chart, ordered by category.
#[derive(Clone, Copy)]
pub struct Series<'a> {
    /// Legend and tooltip label.
    pub name: &'a str,
    /// One contribution per category.
    pub values: &'a [f64],
}
impl<'a> Series<'a> {
    /// Borrow a layer without copying its values.
    pub fn new(name: &'a str, values: &'a [f64]) -> Self {
        Self { name, values }
    }
}

/// Open, high, low and close for a single interval.
#[derive(Clone, Copy, Debug)]
pub struct Candle {
    /// Opening value.
    pub open: f64,
    /// Highest value.
    pub high: f64,
    /// Lowest value.
    pub low: f64,
    /// Closing value.
    pub close: f64,
}
impl Candle {
    /// Construct a candle in OHLC order.
    pub const fn new(open: f64, high: f64, low: f64, close: f64) -> Self {
        Self {
            open,
            high,
            low,
            close,
        }
    }
    fn valid(&self) -> bool {
        [self.low, self.high, self.open, self.close]
            .iter()
            .all(|x| x.is_finite())
            && self.low <= self.open.min(self.close)
            && self.high >= self.open.max(self.close)
    }
}

#[derive(Clone, Copy)]
enum Plot<'a> {
    Line(&'a [f64]),
    Area(&'a [f64]),
    Bar(&'a [f64]),
    Stack(&'a [Series<'a>]),
    Pie(&'a [f64]),
    Donut(&'a [f64]),
    Scatter(&'a [[f64; 2]]),
    Histogram(&'a [f64], usize),
    Heatmap(&'a [&'a [f64]]),
    Radar(&'a [f64]),
    Spark(&'a [f64]),
    Candles(&'a [Candle]),
}

/// A single-frame chart builder. Use a stable egui ID scope when reordering charts.
#[derive(Clone)]
pub struct Chart<'a> {
    plot: Plot<'a>,
    title: &'a str,
    labels: &'a [&'a str],
    rows: &'a [&'a str],
    height: f32,
    grid: bool,
    palette: &'a [Color32],
    interactive: bool,
}
impl<'a> Chart<'a> {
    fn new(plot: Plot<'a>) -> Self {
        Self {
            plot,
            title: "",
            labels: &[],
            rows: &[],
            height: if matches!(plot, Plot::Spark(_)) {
                56.
            } else {
                260.
            },
            grid: true,
            palette: &[],
            interactive: true,
        }
    }
    /// Equally spaced samples. Non-finite values break the line.
    pub fn line(values: &'a [f64]) -> Self {
        Self::new(Plot::Line(values))
    }
    /// Line with signed fill to zero.
    pub fn area(values: &'a [f64]) -> Self {
        Self::new(Plot::Area(values))
    }
    /// Signed bars with a common zero baseline.
    pub fn bar(values: &'a [f64]) -> Self {
        Self::new(Plot::Bar(values))
    }
    /// Stack positive and negative contributions separately.
    pub fn stacked_bar(layers: &'a [Series<'a>]) -> Self {
        Self::new(Plot::Stack(layers))
    }
    /// Positive weights as a fraction of the total.
    pub fn pie(values: &'a [f64]) -> Self {
        Self::new(Plot::Pie(values))
    }
    /// Positive weights around a central total.
    pub fn donut(values: &'a [f64]) -> Self {
        Self::new(Plot::Donut(values))
    }
    /// Points with independent numeric x and y axes.
    pub fn scatter(points: &'a [[f64; 2]]) -> Self {
        Self::new(Plot::Scatter(points))
    }
    /// Equal-width bins, including the maximum in the last bin. Bin count is clamped to 1–512.
    pub fn histogram(samples: &'a [f64], bins: usize) -> Self {
        Self::new(Plot::Histogram(samples, bins.clamp(1, 512)))
    }
    /// Color a row-major matrix. Missing or non-finite cells are blank.
    pub fn heatmap(rows: &'a [&'a [f64]]) -> Self {
        Self::new(Plot::Heatmap(rows))
    }
    /// Compare at least three finite, nonnegative values on a shared radial scale.
    pub fn radar(values: &'a [f64]) -> Self {
        Self::new(Plot::Radar(values))
    }
    /// Compact trend without axes or a background frame.
    pub fn sparkline(values: &'a [f64]) -> Self {
        Self::new(Plot::Spark(values))
    }
    /// OHLC intervals with invalid candles left blank.
    pub fn candlestick(candles: &'a [Candle]) -> Self {
        Self::new(Plot::Candles(candles))
    }
    /// Heading and accessible name.
    pub fn title(mut self, title: &'a str) -> Self {
        self.title = title;
        self
    }
    /// Category names in source order, falling back to one-based numbers.
    pub fn labels(mut self, labels: &'a [&'a str]) -> Self {
        self.labels = labels;
        self
    }
    /// Heatmap row names.
    pub fn row_labels(mut self, labels: &'a [&'a str]) -> Self {
        self.rows = labels;
        self
    }
    /// Total height in logical points.
    pub fn height(mut self, height: f32) -> Self {
        if height.is_finite() {
            self.height = height;
        }
        self
    }
    /// Toggle reference lines.
    pub fn grid(mut self, show: bool) -> Self {
        self.grid = show;
        self
    }
    /// Use a repeating color palette. An empty slice restores theme colors.
    pub fn palette(mut self, colors: &'a [Color32]) -> Self {
        self.palette = colors;
        self
    }
    /// Disable inspection and keyboard focus for decorative plots.
    pub fn interactive(mut self, enabled: bool) -> Self {
        self.interactive = enabled;
        self
    }
    /// Paint the plot and return inspection and selection details.
    pub fn show(self, ui: &mut Ui) -> ChartResponse {
        canvas::show(ui, self)
    }
}
impl Widget for Chart<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        self.show(ui).response
    }
}
