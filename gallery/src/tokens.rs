use crate::app::Gallery;
use egui::{Color32, Ui};
use egui_exekias::{Colors, prelude::*};
use std::fmt::Write;

fn tokens(c: &mut Colors) -> [(&'static str, &mut Color32); 16] {
    [
        ("background", &mut c.background),
        ("sidebar", &mut c.sidebar),
        ("surface", &mut c.surface),
        ("elevated", &mut c.elevated),
        ("hover", &mut c.hover),
        ("border", &mut c.border),
        ("text", &mut c.text),
        ("secondary", &mut c.secondary),
        ("muted", &mut c.muted),
        ("primary", &mut c.primary),
        ("pressed", &mut c.pressed),
        ("focus", &mut c.focus),
        ("destructive", &mut c.destructive),
        ("success", &mut c.success),
        ("warning", &mut c.warning),
        ("info", &mut c.info),
    ]
}

pub fn rust_theme(mut theme: Theme) -> String {
    let mut code = format!(
        "egui_exekias::Theme {{\n    scheme: egui_exekias::Scheme::{:?},\n    colors: egui_exekias::Colors {{\n",
        theme.scheme
    );
    for (name, color) in tokens(&mut theme.colors) {
        let [r, g, b, a] = color.to_array();
        writeln!(
            code,
            "        {name}: egui::Color32::from_rgba_premultiplied({r}, {g}, {b}, {a}),"
        )
        .unwrap();
    }
    write!(code,"    }},\n    radius: {},\n    density: egui_exekias::Density::{:?},\n    reduced_motion: {},\n    disabled_alpha: {:?},\n}}",theme.radius,theme.density,theme.reduced_motion,theme.disabled_alpha).unwrap();
    code
}

impl Gallery {
    pub fn colors(&mut self, ui: &mut Ui) {
        ui.horizontal_wrapped(|ui| {
            for (name, color) in tokens(&mut self.theme.colors) {
                ui.vertical(|ui| {
                    ui.set_width(150.);
                    ui.label(Type::Label.text(name));
                    ui.horizontal(|ui| {
                        ui.color_edit_button_srgba(color).accessible_name(name);
                        let [r, g, b, a] = color.to_srgba_unmultiplied();
                        let mut hex = format!("#{r:02X}{g:02X}{b:02X}");
                        if a != 255 {
                            write!(hex, "{a:02X}").unwrap();
                        }
                        if ui.button(&hex).on_hover_text("Copy hex").clicked() {
                            ui.ctx().copy_text(hex.clone());
                            self.notice = format!("Copied {hex}");
                        }
                    });
                    ui.add_space(6.);
                });
            }
        });
        ui.add(Separator);
        ui.label(Type::H3.text("Theme editor"));
        ui.add(egui::Slider::new(&mut self.theme.radius, 0..=24).text("Corner radius"));
        ui.add(
            egui::Slider::new(&mut self.theme.disabled_alpha, 0.0..=1.0).text("Disabled opacity"),
        );
        ui.horizontal_wrapped(|ui| {
            for d in [Density::Compact, Density::Comfortable, Density::Spacious] {
                ui.selectable_value(&mut self.theme.density, d, format!("{d:?}"));
            }
            ui.add(Switch::new(&mut self.theme.reduced_motion).label("Reduce motion"));
        });
        ui.horizontal_wrapped(|ui| {
            if ui.button("Export JSON").clicked() {
                self.json = serde_json::to_string_pretty(&self.theme).unwrap_or_default();
                self.notice = "Exported current theme".into();
            }
            if ui.button("Import JSON").clicked() {
                match serde_json::from_str::<Theme>(&self.json) {
                    Ok(theme) if (0.0..=1.0).contains(&theme.disabled_alpha) => {
                        self.theme = theme;
                        self.notice = "Theme imported".into();
                    }
                    Ok(_) => self.notice = "Disabled opacity must be between 0 and 1.".into(),
                    Err(error) => self.notice = error.to_string(),
                }
            }
            if ui.button("Copy Rust").clicked() {
                ui.ctx().copy_text(rust_theme(self.theme));
                self.notice = "Copied Rust theme".into();
            }
            if ui.button("Reset theme").clicked() {
                self.theme = Theme::new(self.theme.scheme);
                self.notice = "Restored preset".into();
            }
        });
        ui.weak(&self.notice);
        ui.add(
            egui::TextEdit::multiline(&mut self.json)
                .code_editor()
                .desired_width(f32::INFINITY)
                .desired_rows(5),
        )
        .accessible_name("Theme JSON");
    }
}

#[test]
fn rust_export_preserves_custom_tokens() {
    let mut theme = Theme::light();
    theme.colors.sidebar = Color32::from_rgba_premultiplied(12, 34, 56, 78);
    theme.reduced_motion = true;
    let source = rust_theme(theme);
    assert_eq!(source.matches("from_rgba_premultiplied").count(), 16);
    assert!(source.contains("sidebar: egui::Color32::from_rgba_premultiplied(12, 34, 56, 78)"));
    assert!(source.contains("reduced_motion: true"));
}
