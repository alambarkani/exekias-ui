use crate::{app::Gallery, sample::Page};
use egui::{Ui, vec2};
use egui_exekias::{icons::Lucide, motion, prelude::*};

impl Gallery {
    pub fn foundation(&mut self, ui: &mut Ui) {
        match self.sample.page {
            Page::Spacing => {
                for points in egui_exekias::SPACING {
                    ui.horizontal(|ui| {
                        ui.monospace(format!("{points:2} pt"));
                        let (rect, _) =
                            ui.allocate_exact_size(vec2(points, 20.), egui::Sense::hover());
                        ui.painter().rect_filled(rect, 1, self.theme.colors.focus);
                    });
                }
            }
            Page::Elevation => {
                let c = self.theme.colors;
                for (name, color) in [
                    ("Background", c.background),
                    ("Sidebar", c.sidebar),
                    ("Surface", c.surface),
                    ("Elevated", c.elevated),
                    ("Hover", c.hover),
                ] {
                    egui::Frame::new()
                        .fill(color)
                        .inner_margin(18)
                        .corner_radius(self.theme.radius)
                        .stroke(egui::Stroke::new(1., c.border))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.label(Type::H3.text(name));
                        });
                }
            }
            Page::States => {
                for variant in crate::sample::VARIANTS {
                    ui.label(Type::Label.text(format!("{variant:?}")));
                    ui.horizontal_wrapped(|ui| {
                        ui.add(Button::new("Ready").variant(variant));
                        ui.add(Button::new("Saving").variant(variant).loading(true));
                        ui.add_enabled(false, Button::new("Disabled").variant(variant));
                    });
                }
                ui.add(Separator);
                ui.horizontal_wrapped(|ui| {
                    ui.add(Switch::new(&mut self.state_checked).label("Enabled"));
                    ui.add_enabled(
                        false,
                        Switch::new(&mut self.state_checked).label("Disabled"),
                    );
                });
                let empty = self.state_text.trim().is_empty();
                let mut field = TextInput::new(&mut self.state_text, "Name");
                if empty {
                    field = field.error("Name is required");
                }
                ui.add(field);
            }
            Page::Diagnostics => {
                let size = ui.ctx().content_rect().size();
                ui.label(format!(
                    "{:.0} × {:.0} pt · {:.2} pixels per point · {:?}",
                    size.x,
                    size.y,
                    ui.ctx().pixels_per_point(),
                    self.theme.density
                ));
                let c = self.theme.colors;
                for (surface, bg) in [("Background", c.background), ("Surface", c.surface)] {
                    ui.add(Separator);
                    ui.label(Type::H3.text(surface));
                    for (label, fg, target) in [
                        ("Text", c.text, 4.5),
                        ("Secondary", c.secondary, 4.5),
                        ("Muted", c.muted, 4.5),
                        ("Focus", c.focus, 3.),
                        ("Error", Severity::Error.color(self.theme), 4.5),
                    ] {
                        if !fg.is_opaque() || !bg.is_opaque() {
                            ui.label(format!("{label} · check transparency manually"));
                            continue;
                        }
                        let ratio = egui_exekias::contrast_ratio(fg, bg);
                        let result = if ratio >= target {
                            "Pass"
                        } else {
                            "Low contrast"
                        };
                        ui.label(format!(
                            "{label}   {ratio:.2}:1   {result} (target {target}:1)"
                        ));
                    }
                }
            }
            Page::Colors => self.colors(ui),
            Page::Icons => {
                ui.add(
                    TextInput::new(&mut self.icon_filter, "Find an icon").hint("Search by name"),
                );
                let filter = self.icon_filter.to_lowercase();
                let icons: Vec<_> = Lucide::ALL
                    .iter()
                    .filter(|icon| icon.name().contains(&filter))
                    .collect();
                let columns = (ui.available_width() / 60.).floor().max(1.) as usize;
                egui::ScrollArea::vertical().max_height(480.).show_rows(
                    ui,
                    52.,
                    icons.len().div_ceil(columns),
                    |ui, rows| {
                        for row in rows {
                            ui.horizontal(|ui| {
                                for &icon in icons.iter().skip(row * columns).take(columns) {
                                    if ui
                                        .add(IconButton::new(*icon, icon.name()).size(Size::Large))
                                        .clicked()
                                    {
                                        ui.ctx().copy_text(format!("icons::Lucide::{icon:?}"));
                                        self.notice = format!("Copied {}", icon.name());
                                    }
                                }
                            });
                        }
                    },
                );
                ui.weak(&self.notice);
            }
            Page::Typography => {
                for style in [
                    Type::Display,
                    Type::H1,
                    Type::H2,
                    Type::H3,
                    Type::Body,
                    Type::Button,
                    Type::Label,
                    Type::Caption,
                    Type::Code,
                ] {
                    ui.label(style.text(format!("{style:?}   The art of Exekias")));
                    ui.add(Separator);
                }
            }
            Page::Motion => {
                ui.add(Switch::new(&mut self.theme.reduced_motion).label("Reduce motion"));
                if ui.primary_button("Play transitions").clicked() {
                    self.moving = !self.moving;
                }
                for (index, seconds) in motion::DURATIONS.into_iter().enumerate() {
                    let t = motion::transition(
                        ui.ctx(),
                        ui.scope_id().with(index),
                        self.moving,
                        seconds,
                        self.theme.reduced_motion,
                    );
                    ui.label(format!("{:.0} ms", seconds * 1000.));
                    ui.add(egui::ProgressBar::new(t).fill(self.theme.colors.primary));
                }
            }
            _ => {}
        }
    }
}
