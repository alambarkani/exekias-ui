//! A searchable collection of locally generated SVG prints.
mod demo;
use egui::{Image, Ui, vec2};
use egui_exekias::{icons::Lucide, prelude::*};

struct Print {
    title: &'static str,
    svg: egui::load::Bytes,
    favorite: bool,
}
impl Print {
    fn new(title: &'static str, sky: &str, sun: &str, hills: &str, x: u16) -> Self {
        let svg = format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" width="600" height="360">
        <rect width="600" height="360" fill="#{sky}"/>
        <circle cx="{x}" cy="142" r="86" fill="#{sun}"/>
        <path d="M0 248 Q140 95 {x} 205 T600 168 V360 H0Z" fill="#{hills}"/>
        <path d="M0 180 Q{x} 350 600 212 V360 H0Z" fill="#182844"/>
        <path d="M0 300 Q{x} 238 600 305 V360 H0Z" fill="#0a1328"/>
        </svg>"##
        );
        Self {
            title,
            svg: svg.into_bytes().into(),
            favorite: false,
        }
    }
    fn image(&self) -> Image<'static> {
        Image::from_bytes(
            format!("bytes://{}.svg", self.title.replace(' ', "-")),
            self.svg.clone(),
        )
        .alt_text(self.title)
    }
}
struct Library {
    prints: Vec<Print>,
    query: String,
    favorites_only: bool,
    selected: Option<usize>,
    zoom: f32,
}
impl Default for Library {
    fn default() -> Self {
        Self {
            query: String::new(),
            favorites_only: false,
            selected: None,
            zoom: 1.,
            prints: vec![
                Print::new("Night crossing", "47479c", "ffe0ad", "313575", 400),
                Print::new("Copper hills", "ef9568", "ffe4ab", "b64b44", 170),
                Print::new("Sea glass", "8ad4cb", "fff6db", "33858c", 320),
                Print::new("First light", "ebafc0", "fff8cc", "995e93", 455),
                Print::new("Golden hour", "edb44d", "fff4b8", "ae562c", 260),
                Print::new("Blue valley", "698fcd", "e0eeff", "364f8c", 125),
            ],
        }
    }
}
impl Library {
    fn matches(&self, print: &Print) -> bool {
        (!self.favorites_only || print.favorite)
            && print
                .title
                .to_lowercase()
                .contains(&self.query.trim().to_lowercase())
    }
    fn browse(&mut self, ui: &mut Ui) {
        ui.horizontal_wrapped(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut self.query)
                    .hint_text("Search prints")
                    .desired_width(210.)
                    .margin(9),
            )
            .accessible_name("Search prints");
            ui.add(Switch::new(&mut self.favorites_only).label("Favorites"));
        });
        ui.add_space(12.);
        let columns = ((ui.available_width() + 8.) / 260.).floor().clamp(1., 3.) as usize;
        let width = ((ui.available_width() - ui.spacing().item_spacing.x * (columns - 1) as f32)
            / columns as f32)
            .floor();
        let visible: Vec<_> = self
            .prints
            .iter()
            .enumerate()
            .filter_map(|(i, p)| self.matches(p).then_some(i))
            .collect();
        if visible.is_empty() {
            ui.label("No prints match these filters.");
        }
        for row in visible.chunks(columns) {
            ui.horizontal_top(|ui| {
                for &index in row {
                    let print = &mut self.prints[index];
                    ui.vertical(|ui| {
                        ui.set_width(width);
                        let image = print
                            .image()
                            .fit_to_exact_size(vec2(width, width * 0.6))
                            .corner_radius(8);
                        if ui
                            .add(egui::Button::image(image).frame(false))
                            .accessible_name(print.title)
                            .clicked()
                        {
                            self.selected = Some(index);
                            self.zoom = 1.;
                        }
                        ui.horizontal(|ui| {
                            ui.label(Type::Label.text(print.title));
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    let action = if print.favorite {
                                        "Unfavorite"
                                    } else {
                                        "Favorite"
                                    };
                                    let variant = if print.favorite {
                                        Variant::Primary
                                    } else {
                                        Variant::Ghost
                                    };
                                    if ui
                                        .add(
                                            IconButton::new(
                                                Lucide::Star,
                                                &format!("{action} {}", print.title),
                                            )
                                            .variant(variant)
                                            .size(Size::Small),
                                        )
                                        .clicked()
                                    {
                                        print.favorite = !print.favorite;
                                    }
                                },
                            );
                        });
                        ui.add_space(10.);
                    });
                }
            });
        }
    }
}
impl demo::Demo for Library {
    const NAME: &'static str = "Apollo Library";
    const SUBTITLE: &'static str = "Landscape studies · SVG collection";
    fn content(&mut self, ui: &mut Ui) {
        if let Some(index) = self.selected {
            let print = &self.prints[index];
            ui.horizontal_wrapped(|ui| {
                if ui.button("All prints").clicked() {
                    self.selected = None;
                }
                ui.label(Type::H3.text(print.title));
                ui.weak("SVG · 600 × 360");
            });
            ui.push_id(index, |ui| {
                ui.add(
                    ImageViewer::new(print.image(), &mut self.zoom)
                        .height(ui.available_height() - 50.),
                );
            });
        } else {
            egui::ScrollArea::vertical().show(ui, |ui| self.browse(ui));
        }
    }
}
fn main() -> eframe::Result {
    demo::run::<Library>()
}

#[test]
fn filters_combine() {
    let mut library = Library {
        query: "  NIGHT ".into(),
        favorites_only: true,
        ..Default::default()
    };
    assert!(!library.matches(&library.prints[0]));
    library.prints[0].favorite = true;
    library.prints[1].favorite = true;
    assert!(library.matches(&library.prints[0]));
    assert!(!library.matches(&library.prints[1]));
}
