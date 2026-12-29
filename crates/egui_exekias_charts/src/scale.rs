#[derive(Clone, Copy)]
pub(crate) struct Scale {
    pub min: f64,
    pub max: f64,
}
impl Scale {
    pub fn from(values: impl IntoIterator<Item = f64>) -> Option<Self> {
        let mut min = f64::INFINITY;
        let mut max = f64::NEG_INFINITY;
        for value in values.into_iter().filter(|v| v.is_finite()) {
            min = min.min(value);
            max = max.max(value);
        }
        (min <= max).then_some(Self { min, max })
    }
    pub fn zero(self) -> Self {
        Self {
            min: self.min.min(0.),
            max: self.max.max(0.),
        }
    }
    pub fn expanded(self) -> Self {
        if self.min != self.max {
            return self;
        }
        let delta = (self.min.abs() * 0.1).max(1.);
        Self {
            min: (self.min - delta).max(f64::MIN),
            max: (self.max + delta).min(f64::MAX),
        }
    }
    pub fn ticks(self, target: usize) -> (Self, usize) {
        let step = (self.max - self.min) / target as f64;
        let magnitude = 10_f64.powf(step.log10().floor());
        let step = [1., 2., 2.5, 5., 10.]
            .into_iter()
            .map(|v| v * magnitude)
            .find(|&v| v >= step)
            .unwrap_or(step);
        let min = (self.min / step).floor() * step;
        let max = (self.max / step).ceil() * step;
        let count = ((max - min) / step).round() as usize;
        if min <= self.min
            && max >= self.max
            && min.is_finite()
            && max.is_finite()
            && (1..=target + 2).contains(&count)
        {
            (Self { min, max }, count)
        } else {
            (self, target)
        }
    }
    pub fn fraction(self, value: f64) -> f64 {
        if self.min == self.max {
            return 0.5;
        }
        let span = self.max - self.min;
        if span.is_finite() {
            (value - self.min) / span
        } else {
            (value * 0.5 - self.min * 0.5) / (self.max * 0.5 - self.min * 0.5)
        }
    }
    pub fn value(self, t: f64) -> f64 {
        self.min * (1. - t) + self.max * t
    }
}

pub(crate) fn histogram(values: &[f64], count: usize) -> Option<(Scale, Vec<usize>)> {
    let scale = Scale::from(values.iter().copied())?.expanded();
    let mut bins = vec![0; count];
    for &v in values.iter().filter(|v| v.is_finite()) {
        let i = (scale.fraction(v) * count as f64) as usize;
        bins[i.min(count - 1)] += 1;
    }
    Some((scale, bins))
}

pub(crate) fn number(x: f64) -> String {
    if x == 0. {
        return "0".into();
    }
    if !(0.01..1e5).contains(&x.abs()) {
        return format!("{x:.2e}");
    }
    format!("{x:.2}")
        .trim_end_matches('0')
        .trim_end_matches('.')
        .into()
}

pub(crate) fn label(names: &[&str], i: usize) -> String {
    names
        .get(i)
        .map_or_else(|| (i + 1).to_string(), |s| s.to_string())
}
