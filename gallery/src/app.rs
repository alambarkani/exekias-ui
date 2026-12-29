use crate::sample::{Page, Sample};
use egui::{Align, Color32, Frame, Layout, Margin, Panel, Stroke, Ui, vec2};
use egui_exekias::{icons::Lucide, prelude::*};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
#[serde(default)]
pub struct Gallery {
    pub sample: Sample,
    pub theme: Theme,
    pub inspector: bool,
    #[serde(skip)]
    search: String,
    #[serde(skip)]
    menu: bool,
    #[serde(skip)]
    pub icon_filter: String,
    #[serde(skip)]
    pub json: String,
    #[serde(skip)]
    pub notice: String,

    #[serde(skip)]
    pub moving: bool,
    #[serde(skip)]
    pub state_text: String,
    #[serde(skip)]
    pub state_checked: bool,
    #[serde(skip)]
    pub docs: bool,
}
impl Default for Gallery {
    fn default() -> Self {
        Self {
            sample: Sample::default(),
            theme: Theme::default(),
            inspector: true,
            search: String::new(),
            menu: false,
            icon_filter: String::new(),
            json: String::new(),
            notice: String::new(),

            moving: false,
            state_text: String::new(),
            state_checked: false,
            docs: false,
        }
    }
}
impl Gallery {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let app: Self = cc
            .storage
            .and_then(|s| eframe::get_value(s, eframe::APP_KEY))
            .unwrap_or_default();
        egui_exekias::install(&cc.egui_ctx, app.theme);
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(name) = std::env::args().nth(1)
            && let Some(&page) = Page::GROUPS
                .iter()
                .flat_map(|(_, pages)| pages.iter())
                .find(|page| page.details().0.eq_ignore_ascii_case(&name))
        {
            return Self {
                sample: Sample::new(page),
                ..app
            };
        }
        app
    }
    fn navigation(&mut self, ui: &mut Ui, focus_search: bool) {
        let c = self.theme.colors;
        ui.horizontal(|ui| {
            ui.add(
                Lucide::Amphora
                    .size(29.)
                    .color(Color32::from_rgb(223, 135, 83)),
            );
            ui.label(Type::H3.text("Exekias UI"));
        });
        ui.add_space(14.);
        let search = ui
            .add(
                egui::TextEdit::singleline(&mut self.search)
                    .hint_text(format!(
                        "Search pages     {}",
                        Shortcut::command(egui::Key::K).label(ui.ctx())
                    ))
                    .margin(9)
                    .desired_width(f32::INFINITY),
            )
            .accessible_name("Search pages");
        if focus_search {
            search.request_focus();
        }
        let filter = self.search.to_lowercase();
        let mut submit = search.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        egui::ScrollArea::vertical().animated(false).show(ui, |ui| {
            for &(title, pages) in Page::GROUPS {
                if !pages
                    .iter()
                    .any(|p| p.details().0.to_lowercase().contains(&filter))
                {
                    continue;
                }
                ui.add_space(18.);
                ui.label(
                    Type::Caption
                        .text(title)
                        .color(c.muted)
                        .variation(b"wght", 600.),
                );
                ui.add_space(2.);
                ui.spacing_mut().item_spacing.y = 4.;
                for &page in pages {
                    let (name, icon, _) = page.details();
                    if !name.to_lowercase().contains(&filter) {
                        continue;
                    }
                    let selected = page == self.sample.page;
                    let (rect, r) = ui
                        .allocate_exact_size(vec2(ui.available_width(), 36.), egui::Sense::click());
                    if selected
                        && ui.ctx().cumulative_frame_nr() == 0
                        && !ui.clip_rect().contains(rect.center())
                    {
                        r.scroll_to_me(Some(Align::Center));
                        ui.ctx().request_repaint();
                    }
                    r.widget_info(|| {
                        egui::WidgetInfo::selected(egui::Role::Button, true, selected, name)
                    });
                    let color = if selected {
                        c.focus
                    } else if r.hovered() {
                        c.text
                    } else {
                        c.secondary
                    };
                    if selected || r.hovered() {
                        ui.painter().rect_filled(
                            rect,
                            6,
                            if selected {
                                c.primary.gamma_multiply(0.17)
                            } else {
                                c.hover
                            },
                        );
                    }
                    if r.has_focus() {
                        ui.painter().rect_stroke(
                            rect,
                            6,
                            Stroke::new(2., c.focus),
                            egui::StrokeKind::Inside,
                        );
                    }
                    icon.size(17.).color(color).image().paint_at(
                        ui,
                        egui::Rect::from_center_size(
                            rect.left_center() + vec2(19., 0.),
                            vec2(17., 17.),
                        ),
                    );
                    ui.painter().text(
                        rect.left_center() + vec2(38., 0.),
                        egui::Align2::LEFT_CENTER,
                        name,
                        egui::FontId::proportional(14.),
                        color,
                    );
                    if r.clicked() || submit {
                        submit = false;
                        self.sample = Sample::new(page);
                        self.menu = false;
                        self.docs = false;
                    }
                }
            }
            ui.add_space(16.);
            ui.add(Separator);
            ui.weak(concat!("Exekias UI  /  v", env!("CARGO_PKG_VERSION")));
        });
    }
    fn top(&mut self, ui: &mut Ui, narrow: bool) {
        let page = self.sample.page;
        ui.horizontal_centered(|ui| {
            if narrow
                && ui
                    .add(IconButton::new(Lucide::Menu, "Navigation"))
                    .clicked()
            {
                self.menu = !self.menu;
            }
            if ui.available_width() > 480. {
                ui.weak(if page.foundation() {
                    "Foundations"
                } else {
                    "Components"
                });
                ui.add(
                    Lucide::ChevronRight
                        .size(14.)
                        .color(self.theme.colors.muted),
                );
            }
            ui.label(Type::Label.text(page.details().0));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if !narrow
                    && !page.foundation()
                    && ui
                        .add(IconButton::new(Lucide::PanelRight, "Toggle properties"))
                        .clicked()
                {
                    self.inspector = !self.inspector;
                }
                egui::ComboBox::from_id_salt("theme")
                    .width(120.)
                    .selected_text(format!("{:?}", self.theme.scheme))
                    .show_ui(ui, |ui| {
                        for scheme in [
                            Scheme::Obsidian,
                            Scheme::Porcelain,
                            Scheme::Midnight,
                            Scheme::Graphite,
                        ] {
                            if ui
                                .selectable_label(
                                    scheme == self.theme.scheme,
                                    format!("{scheme:?}"),
                                )
                                .clicked()
                            {
                                self.theme = Theme {
                                    density: self.theme.density,
                                    reduced_motion: self.theme.reduced_motion,
                                    ..Theme::new(scheme)
                                };
                            }
                        }
                    });
                ui.add(Lucide::Palette.size(17.).color(self.theme.colors.secondary));
            });
        });
    }
    pub(crate) fn draw(&mut self, ui: &mut Ui) {
        let previous = self.theme;
        let c = self.theme.colors;
        let narrow = Breakpoints::default().current(ui) != WidthClass::Wide;
        let search = Shortcut::command(egui::Key::K)
            .while_editing(true)
            .consume(ui);
        if search {
            self.menu = narrow;
        }
        let side = Frame::new()
            .fill(c.sidebar)
            .inner_margin(Margin::symmetric(16, 20))
            .stroke(Stroke::new(1., c.border));
        if !narrow {
            Panel::left("navigation")
                .default_size(230.)
                .size_range(200. ..=300.)
                .frame(side)
                .show(ui, |ui| self.navigation(ui, search));
        }
        Panel::top("tools")
            .exact_size(60.)
            .frame(
                Frame::new()
                    .fill(c.sidebar)
                    .inner_margin(Margin::symmetric(20, 0))
                    .stroke(Stroke::new(1., c.border)),
            )
            .show(ui, |ui| self.top(ui, narrow));
        if narrow && self.menu {
            egui::Window::new("Pages")
                .collapsible(false)
                .default_width(230.)
                .show(ui.ctx(), |ui| self.navigation(ui, search));
        }
        let properties = self.inspector && !self.sample.page.foundation();
        if properties && !narrow {
            Panel::right("properties")
                .default_size(264.)
                .size_range(220. ..=320.)
                .frame(side)
                .show(ui, |ui| {
                    egui::ScrollArea::vertical().show(ui, |ui| self.properties(ui));
                });
        }
        #[cfg(feature = "debug")]
        Panel::bottom("diagnostics").show(ui, |ui| {
            ui.label(format!(
                "Frame interval {:.2} ms",
                ui.input(|i| i.stable_dt) * 1000.
            ));
        });
        egui::CentralPanel::default()
            .frame(
                Frame::new()
                    .fill(c.background)
                    .inner_margin(if narrow { 16 } else { 30 }),
            )
            .show(ui, |ui| {
                egui::ScrollArea::vertical()
                    .id_salt(self.sample.page.details().0)
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        let (title, _, description) = self.sample.page.details();
                        ui.label(Type::Display.text(title));
                        ui.colored_label(c.secondary, description);
                        ui.add_space(14.);
                        if self.sample.page.foundation() {
                            self.foundation(ui);
                        } else {
                            if narrow {
                                egui::CollapsingHeader::new("Properties")
                                    .default_open(false)
                                    .show(ui, |ui| self.properties(ui));
                            }
                            self.workspace(ui);
                        }
                        ui.add_space(20.);
                    });
            });
        if previous != self.theme {
            self.theme.apply(ui.ctx());
            ui.ctx().request_repaint();
        }
    }
}
impl eframe::App for Gallery {
    fn ui(&mut self, ui: &mut Ui, _: &mut eframe::Frame) {
        self.draw(ui);
        #[cfg(target_arch = "wasm32")]
        if let Some(document) = web_sys::window().and_then(|window| window.document()) {
            let title = format!("{} | Exekias UI", self.sample.page.details().0);
            if document.title() != title {
                document.set_title(&title);
            }
        }
    }
    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        eframe::set_value(storage, eframe::APP_KEY, self);
    }
}
