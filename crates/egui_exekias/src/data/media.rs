use crate::{IconButton, Size, Theme, Type, icons::Lucide};
use egui::{Align, Image, Layout, Response, ScrollArea, Ui, Widget, vec2};

/// Bounded image viewport with fit, zoom and scrolling.
pub struct ImageViewer<'a> {
    image: Image<'a>,
    zoom: &'a mut f32,
    height: f32,
}
impl<'a> ImageViewer<'a> {
    /// Bind a scale relative to the fitted image. Supply alt text through Image.
    pub fn new(image: Image<'a>, zoom: &'a mut f32) -> Self {
        Self {
            image,
            zoom,
            height: 240.,
        }
    }
    /// Viewport height excluding the toolbar.
    pub fn height(mut self, height: f32) -> Self {
        self.height = height.max(40.);
        self
    }
}
impl Widget for ImageViewer<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let old = *self.zoom;
        let mut zoom = if old.is_finite() {
            old.clamp(0.25, 4.)
        } else {
            1.
        };
        let mut r = ui
            .vertical(|ui| {
                ui.horizontal(|ui| {
                    if ui
                        .add_enabled(
                            zoom > 0.25,
                            IconButton::new(Lucide::Minus, "Zoom out").size(Size::Small),
                        )
                        .clicked()
                    {
                        zoom = (zoom / 1.25).max(0.25);
                    }
                    ui.label(Type::Code.text(format!("{:.0}%", zoom * 100.)));
                    if ui
                        .add_enabled(
                            zoom < 4.,
                            IconButton::new(Lucide::Plus, "Zoom in").size(Size::Small),
                        )
                        .clicked()
                    {
                        zoom = (zoom * 1.25).min(4.);
                    }
                    if ui.button("Fit").clicked() {
                        zoom = 1.;
                    }
                });
                let viewport = vec2(ui.available_width(), self.height);
                let mut area = ScrollArea::both()
                    .max_height(self.height)
                    .auto_shrink([false, false]);
                if zoom <= 1. {
                    area = area.scroll_offset(egui::Vec2::ZERO);
                }
                area.show(ui, |ui| {
                    ui.allocate_ui_with_layout(
                        viewport * zoom.max(1.),
                        Layout::top_down(Align::Center).with_main_align(Align::Center),
                        |ui| {
                            ui.add(
                                self.image
                                    .fit_to_exact_size(viewport * zoom)
                                    .maintain_aspect_ratio(true),
                            );
                        },
                    );
                });
            })
            .response;
        if ui.is_enabled() && old != zoom {
            *self.zoom = zoom;
            r.mark_changed();
        }
        r
    }
}

/// A summary value with optional supporting text and directional change.
pub struct StatisticCard<'a> {
    title: &'a str,
    value: &'a str,
    detail: &'a str,
    change: Option<f32>,
}
impl<'a> StatisticCard<'a> {
    /// Use formatted strings so applications can localize numbers and units.
    pub fn new(title: &'a str, value: &'a str) -> Self {
        Self {
            title,
            value,
            detail: "",
            change: None,
        }
    }
    /// Display the comparison period or a note.
    pub fn detail(mut self, detail: &'a str) -> Self {
        self.detail = detail;
        self
    }
    /// A signed percentage, e.g. 4.2 displays +4.2%.
    pub fn change(mut self, percent: f32) -> Self {
        self.change = Some(percent);
        self
    }
}
impl Widget for StatisticCard<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let c = Theme::current(ui).colors;
        crate::Card::new()
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(Type::Label.text(self.title).color(c.secondary));
                ui.horizontal_wrapped(|ui| {
                    ui.label(Type::Display.text(self.value));
                    if let Some(percent) = self.change {
                        let level = if percent > 0. {
                            crate::Severity::Success
                        } else if percent < 0. {
                            crate::Severity::Error
                        } else {
                            crate::Severity::Info
                        };
                        ui.add(crate::Badge::new(&format!("{percent:+.1}%")).severity(level));
                    }
                });
                if !self.detail.is_empty() {
                    ui.weak(self.detail);
                }
            })
            .response
    }
}
