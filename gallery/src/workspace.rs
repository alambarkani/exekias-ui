use crate::{
    app::Gallery,
    sample::{Page, SIZES, Sample, VARIANTS},
};
use egui::{Align, Frame, Layout, Stroke, Ui, vec2};
use egui_exekias::{icons::Lucide, prelude::*};

fn select<T: Copy + PartialEq + std::fmt::Debug>(
    ui: &mut Ui,
    label: &str,
    value: &mut T,
    options: &[T],
) {
    ui.add_space(8.);
    ui.label(Type::Label.text(label));
    egui::ComboBox::from_id_salt(label)
        .width(ui.available_width())
        .selected_text(format!("{value:?}"))
        .show_ui(ui, |ui| {
            for &option in options {
                ui.selectable_value(value, option, format!("{option:?}"));
            }
        });
}
impl Gallery {
    pub fn properties(&mut self, ui: &mut Ui) {
        let s = &mut self.sample;
        let page = s.page;
        ui.horizontal(|ui| {
            ui.add(
                Lucide::SlidersHorizontal
                    .size(16.)
                    .color(self.theme.colors.secondary),
            );
            ui.label(Type::H3.text("Properties"));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui
                    .add(IconButton::new(Lucide::RotateCcw, "Reset properties").size(Size::Small))
                    .clicked()
                {
                    *s = Sample::new(page);
                }
            });
        });
        ui.add_space(6.);
        ui.add(Separator);
        ui.add_space(6.);
        if let Page::Showcase(example) = page {
            s.showcase.inspector(ui, example);
        } else if !page.label().is_empty() {
            ui.add(TextInput::new(&mut s.label, "Label"));
        } else if page == Page::Separator {
            ui.weak("The divider follows the current layout direction.");
        }
        if page.action() {
            select(ui, "Variant", &mut s.variant, &VARIANTS);
        }
        if page.sized() {
            select(ui, "Size", &mut s.size, &SIZES);
        }
        if page == Page::Card {
            ui.label("Padding");
            ui.add(egui::Slider::new(&mut s.padding, 0..=40));
        }
        ui.add_space(12.);
        ui.add(Separator);
        ui.add_space(6.);
        if page == Page::Button {
            ui.add(Switch::new(&mut s.icon).label("Leading icon"));
        }
        if page.action() {
            ui.add(Switch::new(&mut s.loading).label("Loading"));
        }
        if page == Page::TextInput {
            ui.add(Switch::new(&mut s.error).label("Validation error"));
        }
        if matches!(page, Page::Switch | Page::Checkbox) {
            ui.add(Switch::new(&mut s.checked).label("Checked"));
        }
        if page.sized() || matches!(page, Page::Control(_)) {
            ui.add(Switch::new(&mut s.disabled).label("Disabled"));
        }
        ui.add_space(12.);
        ui.label(
            Type::Caption
                .text("ENVIRONMENT")
                .color(self.theme.colors.muted),
        );
        ui.label("Preview theme");
        egui::ComboBox::from_id_salt("local_theme")
            .width(ui.available_width())
            .selected_text(
                s.local
                    .map_or_else(|| "Inherit".into(), |v| format!("{v:?}")),
            )
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut s.local, None, "Inherit");
                for scheme in [
                    Scheme::Obsidian,
                    Scheme::Porcelain,
                    Scheme::Midnight,
                    Scheme::Graphite,
                ] {
                    ui.selectable_value(&mut s.local, Some(scheme), format!("{scheme:?}"));
                }
            });
        select(
            ui,
            "Gallery density",
            &mut self.theme.density,
            &[Density::Compact, Density::Comfortable, Density::Spacious],
        );
        ui.add_space(4.);
        ui.add(Switch::new(&mut self.theme.reduced_motion).label("Reduce motion"));
    }
    pub fn workspace(&mut self, ui: &mut Ui) {
        let preview_theme = self.sample.preview_theme(self.theme);
        let c = preview_theme.colors;
        let page = self.sample.page;
        ui.horizontal(|ui| {
            if ui.selectable_label(!self.docs, "Preview").clicked() {
                self.docs = false;
            }
            if ui.selectable_label(self.docs, "Usage").clicked() {
                self.docs = true;
            }
            if !self.sample.demo.outcome.is_empty() {
                ui.weak(&self.sample.demo.outcome);
            }
            if self.sample.clicks > 0 {
                ui.weak(format!("Activated {} times", self.sample.clicks));
            }
        });
        if self.docs {
            Card::new().show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(Type::H3.text("Implementation notes"));
                ui.label(page.usage());
            });
        } else {
            Frame::new()
                .fill(c.sidebar)
                .corner_radius(10)
                .stroke(Stroke::new(1., c.border))
                .show(ui, |ui| {
                    let width = ui.available_width();
                    let height = if let Page::Showcase(example) = page {
                        208.0_f32.max(example.height() + 36.)
                    } else {
                        208.
                    };
                    ui.set_min_width(width);
                    ui.set_min_height(height);
                    let rect = egui::Rect::from_min_size(ui.cursor().min, vec2(width, height));
                    for x in (12..width as usize).step_by(20) {
                        for y in (12..height as usize).step_by(20) {
                            ui.painter().circle_filled(
                                rect.min + vec2(x as f32, y as f32),
                                1.,
                                c.border,
                            );
                        }
                    }
                    ui.allocate_ui_with_layout(
                        rect.size(),
                        Layout::top_down(Align::Center),
                        |ui| {
                            ui.set_clip_rect(rect.intersect(ui.clip_rect()));
                            let content_height = match page {
                                Page::TextInput => {
                                    self.sample.size.height(preview_theme)
                                        + if self.sample.error { 52. } else { 24. }
                                }
                                Page::Showcase(example) => example.height(),
                                Page::Control(control) => control.height(),
                                Page::Card => 52. + 2. * self.sample.padding as f32,
                                Page::Separator => 64.,
                                _ => self.sample.size.height(preview_theme),
                            };
                            ui.add_space(((height - content_height) * 0.5).max(0.));
                            if matches!(
                                page,
                                Page::TextInput
                                    | Page::Separator
                                    | Page::Card
                                    | Page::Control(_)
                                    | Page::Showcase(_)
                            ) {
                                ui.allocate_ui_with_layout(
                                    vec2(
                                        (width - 36.).min(if let Page::Showcase(example) = page {
                                            use crate::showcase::Example::*;
                                            if example.chart()
                                                || example.editor()
                                                || example.utility()
                                                || matches!(
                                                    page,
                                                    Page::Showcase(
                                                        Table
                                                            | DataGrid
                                                            | ImageViewer
                                                            | CodeBlock
                                                            | MarkdownViewer
                                                    )
                                                )
                                            {
                                                580.
                                            } else {
                                                350.
                                            }
                                        } else {
                                            280.
                                        }),
                                        content_height,
                                    ),
                                    Layout::top_down(Align::Min),
                                    |ui| self.sample.preview(ui),
                                );
                            } else {
                                self.sample.preview(ui);
                            }
                        },
                    );
                });
        }
        if page.action() {
            ui.add_space(10.);
            ui.label(Type::H3.text("Variants"));
            ui.horizontal_wrapped(|ui| {
                for variant in VARIANTS {
                    let clicked = if page == Page::Button {
                        ui.add(Button::new(&format!("{variant:?}")).variant(variant))
                            .clicked()
                    } else {
                        ui.add(
                            IconButton::new(Lucide::Settings, &format!("{variant:?}"))
                                .variant(variant),
                        )
                        .clicked()
                    };
                    if clicked {
                        self.sample.variant = variant;
                    }
                }
            });
        }
        ui.add_space(12.);
        ui.add(CodeBlock::rust(&self.sample.code()));
    }
}
