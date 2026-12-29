use crate::{
    app::Gallery,
    sample::{Page, Sample},
};
use egui::{Context, Pos2, RawInput, Rect, epaint::Shape, vec2};

#[test]
fn pages_render_at_mobile_and_desktop_widths() {
    for width in [420., 1280.] {
        let ctx = Context::default();
        let mut app = Gallery::default();
        egui_exekias::install(&ctx, app.theme);
        for page in Page::GROUPS
            .iter()
            .flat_map(|(_, group)| group.iter().copied())
        {
            app.sample = Sample::new(page);
            let screen = Rect::from_min_size(Pos2::ZERO, vec2(width, 840.));
            let mut out = ctx.run_ui(
                RawInput {
                    screen_rect: Some(screen),
                    ..Default::default()
                },
                |ui| app.draw(ui),
            );
            out.textures_delta.clear();
            assert!(!out.shapes.is_empty());
            if !page.foundation() {
                let preview = out
                    .shapes
                    .iter()
                    .find_map(|s| match &s.shape {
                        Shape::Rect(r)
                            if r.fill == app.theme.colors.sidebar
                                && r.rect.width() > 300.
                                && r.rect.height() > 100. =>
                        {
                            Some(r.rect)
                        }
                        _ => None,
                    })
                    .expect("preview surface");
                assert!(preview.height() >= 208.);
                let dots = out
                    .shapes
                    .iter()
                    .filter_map(|s| match &s.shape {
                        Shape::Circle(circle)
                            if circle.radius == 1. && circle.fill == app.theme.colors.border =>
                        {
                            Some(circle.center)
                        }
                        _ => None,
                    })
                    .collect::<Vec<_>>();
                assert!(!dots.is_empty());
                assert!(dots.iter().all(|&dot| preview.contains(dot)), "{page:?}");
            }
            out.drop_without_applying_deltas();
        }
    }
}
#[test]
fn snippet_preserves_escaped_labels_and_properties() {
    let sample = Sample {
        label: "Save \"α\"".into(),
        disabled: true,
        loading: true,
        ..Default::default()
    };
    let source = sample.code();
    assert!(source.contains(r#"Button::new("Save \"α\"")"#));
    assert!(source.contains("ui.add_enabled(false,"));
    assert!(source.contains(".loading(true)"));
    assert_eq!(
        egui_exekias::highlight_rust(&source, egui_exekias::Theme::dark().colors).text,
        source
    );
}

#[test]
fn form_input_is_never_exported_with_gallery_settings() {
    use crate::controls::Control;
    for page in Page::GROUPS
        .iter()
        .flat_map(|(_, pages)| pages.iter().copied())
    {
        if !matches!(page, Page::Control(_)) {
            continue;
        }
        let mut sample = Sample::new(page);
        sample.disabled = true;
        sample.label = "Custom label".into();
        let code = sample.code();
        assert!(code.contains("ui.add_enabled_ui(false"), "{page:?}");
        assert!(!code.contains("LABEL"));
        if page != Page::Control(Control::ButtonGroup) {
            assert!(code.contains("Custom label"));
        }
        let json = serde_json::to_string(&sample).unwrap();
        assert!(!json.contains("demo"));
        let restored: Sample = serde_json::from_str(&json).unwrap();
        assert_eq!(restored.page, page);
        assert_eq!(restored.code(), code);
    }
}

#[test]
fn showcase_snippets_cover_every_rendered_example() {
    let mut count = 0;
    for page in Page::GROUPS
        .iter()
        .flat_map(|(_, pages)| pages.iter().copied())
    {
        if let Page::Showcase(_) = page {
            let sample = Sample::new(page);
            let code = sample.code();
            assert!(
                code.contains("ui.")
                    || code.contains("(ui,")
                    || code.contains("(ui)")
                    || code.contains("ui,\n"),
                "Missing preview body for {page:?}: {code}"
            );
            assert!(!code.contains("pub fn "));
            assert_eq!(
                egui_exekias::highlight_rust(&code, egui_exekias::Theme::dark().colors).text,
                code
            );
            count += 1;
        }
    }
    assert_eq!(count, 94);
}

#[test]
fn opening_a_deep_link_reveals_its_sidebar_entry() {
    use crate::showcase::Example;
    let ctx = Context::default();
    let mut app = Gallery::default();
    app.sample = Sample::new(Page::Showcase(Example::Alert));
    egui_exekias::install(&ctx, app.theme);
    let mut visible = false;
    for _ in 0..3 {
        let out = ctx.run_ui(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1280., 840.))),
                ..Default::default()
            },
            |ui| app.draw(ui),
        );
        visible=out.shapes.iter().any(|s|matches!(&s.shape,Shape::Text(label) if label.galley.text()=="Alert"&&label.pos.x<220.&&s.clip_rect.contains(label.pos)));
        out.drop_without_applying_deltas();
    }
    assert!(visible);
}

#[test]
fn dock_layout_round_trips_through_eframe_storage() {
    use egui_exekias::prelude::*;
    #[derive(Default)]
    struct Memory(std::collections::HashMap<String, String>);
    impl eframe::Storage for Memory {
        fn set_string(&mut self, key: &str, value: String) {
            self.0.insert(key.into(), value);
        }
        fn get_string(&self, key: &str) -> Option<String> {
            self.0.get(key).cloned()
        }
        fn remove_string(&mut self, key: &str) {
            self.0.remove(key);
        }
        fn flush(&mut self) {}
    }
    let mut storage = Memory::default();
    let mut layout = DockState::new(vec!["Source".to_owned()]);
    layout
        .main_surface_mut()
        .split_right(DockNode::root(), 0.6, vec!["Log".to_owned()]);
    eframe::set_value(
        &mut storage,
        "layout",
        &SavedLayout::capture("ide", 1, &layout),
    );
    let saved: SavedLayout = eframe::get_value(&storage, "layout").unwrap();
    let default = DockState::new(vec![
        "Source".to_owned(),
        "Log".to_owned(),
        "Files".to_owned(),
    ]);
    let restored = saved.restore("ide", 1, default);
    assert_eq!(restored.iter_all_tabs().count(), 2);
    assert_eq!(restored.main_surface().len(), layout.main_surface().len());
}

#[test]
fn scoped_previews_at_high_zoom_preserve_gallery_theme() {
    use egui_exekias::{Density, Scheme, Theme};
    let ctx = Context::default();
    let theme = Theme {
        reduced_motion: true,
        density: Density::Spacious,
        ..Theme::dark()
    };
    egui_exekias::install(&ctx, theme);
    ctx.set_zoom_factor(1.5);
    for page in Page::GROUPS
        .iter()
        .flat_map(|(_, pages)| pages.iter().copied())
        .filter(|p| !p.foundation())
    {
        let mut sample = Sample::new(page);
        sample.local = Some(Scheme::Porcelain);
        assert!(sample.code().contains("ui.with_theme("));
        assert!(sample.preview_theme(theme).reduced_motion);
        assert_eq!(sample.preview_theme(theme).density, theme.density);
        ctx.run_ui(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(960., 720.))),
                ..Default::default()
            },
            |ui| {
                sample.preview(ui);
                assert_eq!(Theme::current(ui), theme);
            },
        )
        .drop_without_applying_deltas();
    }
}
