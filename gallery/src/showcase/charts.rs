use egui_exekias::prelude::*;
pub fn line_chart(ui: &mut egui::Ui, interactive: bool, grid_lines: bool) {
    Chart::line(&[32., 44., 39., 57., 62., 53., 72., 68., 87., 78., 94., 108.])
        .labels(&[
            "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
        ])
        .title("Monthly visits")
        .height(278.)
        .interactive(interactive)
        .grid(grid_lines)
        .show(ui);
}
pub fn area_chart(ui: &mut egui::Ui, interactive: bool, grid_lines: bool) {
    Chart::area(&[8., 15., 14., 24., 18., 28., 34., 29., 38., 46., 37., 52.])
        .labels(&[
            "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
        ])
        .title("Monthly acquisitions")
        .height(278.)
        .interactive(interactive)
        .grid(grid_lines)
        .show(ui);
}
pub fn bar_chart(ui: &mut egui::Ui, interactive: bool, grid_lines: bool) {
    Chart::bar(&[18., 32., -12., 25., -6., 37.])
        .labels(&["Jan", "Feb", "Mar", "Apr", "May", "Jun"])
        .title("Collection change")
        .height(278.)
        .interactive(interactive)
        .grid(grid_lines)
        .show(ui);
}
pub fn stacked_bar_chart(ui: &mut egui::Ui, interactive: bool, grid_lines: bool) {
    Chart::stacked_bar(&[
        Series::new("Ceramics", &[20., 30., 18., 42., 35., 26.]),
        Series::new("Bronzes", &[12., 16., 17., 8., 24., 20.]),
        Series::new("Coins", &[8., 10., 14., 17., 10., 18.]),
    ])
    .labels(&["Jan", "Feb", "Mar", "Apr", "May", "Jun"])
    .title("Archive by period")
    .height(278.)
    .interactive(interactive)
    .grid(grid_lines)
    .show(ui);
}
pub fn pie_chart(ui: &mut egui::Ui, interactive: bool) {
    Chart::pie(&[430., 285., 160., 125.])
        .labels(&["Athens", "Corinth", "Rhodes", "Sparta"])
        .title("Objects by origin")
        .height(278.)
        .interactive(interactive)
        .show(ui);
}
pub fn donut_chart(ui: &mut egui::Ui, interactive: bool) {
    Chart::donut(&[430., 285., 160., 125.])
        .labels(&["Athens", "Corinth", "Rhodes", "Sparta"])
        .title("Objects by origin")
        .height(278.)
        .interactive(interactive)
        .show(ui);
}
pub fn scatter_plot(ui: &mut egui::Ui, interactive: bool, grid_lines: bool) {
    Chart::scatter(&[
        [8., 9.],
        [12., 14.],
        [17., 12.],
        [19., 18.],
        [23., 13.],
        [25., 22.],
        [28., 18.],
        [31., 20.],
        [34., 27.],
        [35., 19.],
        [38., 26.],
        [39., 30.],
        [42., 27.],
        [47., 32.],
        [50., 29.],
    ])
    .title("Height and diameter (cm)")
    .height(278.)
    .interactive(interactive)
    .grid(grid_lines)
    .show(ui);
}
pub fn histogram(ui: &mut egui::Ui, interactive: bool, grid_lines: bool, bins: usize) {
    Chart::histogram(
        &[
            8., 10., 12., 13., 14., 16., 16., 17., 17., 18., 18., 18., 19., 20., 20., 20., 21.,
            22., 22., 22., 23., 24., 24., 25., 26., 27., 28., 30., 32.,
        ],
        bins,
    )
    .title("Vessel height (cm)")
    .height(278.)
    .interactive(interactive)
    .grid(grid_lines)
    .show(ui);
}
pub fn heatmap(ui: &mut egui::Ui, interactive: bool) {
    Chart::heatmap(&[
        &[2., 5., 7., 13., 19., 12., 5.],
        &[4., 7., 11., 16., 14., 9., 6.],
        &[7., 12., 15., 9., 13., 17., 10.],
        &[14., 19., 22., 16., 18., 22., 17.],
        &[3., 4., 6., 8., 4., 6., 4.],
    ])
    .row_labels(&["09:00", "11:00", "13:00", "15:00", "17:00"])
    .labels(&["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"])
    .title("Visits by weekday and hour")
    .height(278.)
    .interactive(interactive)
    .show(ui);
}
pub fn radar_chart(ui: &mut egui::Ui, interactive: bool, grid_lines: bool) {
    Chart::radar(&[82., 64., 92., 58., 76., 51.])
        .labels(&["Attica", "Crete", "Rhodes", "Sparta", "Delos", "Corinth"])
        .title("Collection coverage")
        .height(278.)
        .interactive(interactive)
        .grid(grid_lines)
        .show(ui);
}
pub fn sparkline(ui: &mut egui::Ui, interactive: bool) {
    Chart::sparkline(&[
        4., 6., 5., 9., 10., 8., 12., 16., 14., 13., 16., 17., 22., 19., 21., 24., 19., 14., 15.,
        12., 16., 12., 9., 8.,
    ])
    .title("Visits over 24 hours")
    .height(105.)
    .interactive(interactive)
    .show(ui);
}
pub fn candlestick_chart(ui: &mut egui::Ui, interactive: bool, grid_lines: bool) {
    Chart::candlestick(&[
        Candle::new(34., 42., 30., 39.),
        Candle::new(39., 45., 33., 35.),
        Candle::new(35., 48., 31., 44.),
        Candle::new(44., 52., 41., 50.),
        Candle::new(50., 51., 39., 43.),
        Candle::new(43., 48., 35., 38.),
        Candle::new(38., 53., 36., 49.),
        Candle::new(49., 57., 45., 54.),
    ])
    .labels(&["04", "05", "06", "07", "08", "11", "12", "13"])
    .title("Daily price range")
    .height(278.)
    .interactive(interactive)
    .grid(grid_lines)
    .show(ui);
}
