use crate::{Button, Size, Theme, Type, Variant, icons::Lucide};
use egui::{Align2, FontId, Response, Role, Sense, Ui, Vec2, Widget, WidgetInfo};

/// Round profile picture with a name-derived monogram by default.
pub struct Avatar<'a> {
    name: &'a str,
    image: Option<egui::Image<'a>>,
    size: f32,
}
impl<'a> Avatar<'a> {
    /// Use the full display name for the tooltip and accessible label.
    pub fn new(name: &'a str) -> Self {
        Self {
            name,
            image: None,
            size: 38.,
        }
    }
    /// Draw a loaded image instead of initials.
    pub fn image(mut self, image: egui::Image<'a>) -> Self {
        self.image = Some(image);
        self
    }
    /// Diameter in points.
    pub fn size(mut self, size: f32) -> Self {
        self.size = size.clamp(16., 240.);
        self
    }
}
fn initials(name: &str) -> String {
    let mut parts = name.split_whitespace();
    let Some(first) = parts.next() else {
        return "?".into();
    };
    first
        .chars()
        .next()
        .into_iter()
        .chain(parts.next_back().and_then(|word| word.chars().next()))
        .flat_map(char::to_uppercase)
        .take(2)
        .collect()
}
impl Widget for Avatar<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let (rect, r) = ui.allocate_exact_size(Vec2::splat(self.size), Sense::hover());
        r.widget_info(|| WidgetInfo::labeled(Role::Image, ui.is_enabled(), self.name));
        if let Some(image) = self.image {
            image
                .corner_radius((self.size / 2.) as u8)
                .paint_at(ui, rect);
        } else {
            let c = Theme::current(ui).colors;
            let accent = [c.primary, c.success, c.warning, c.info]
                [self.name.bytes().map(usize::from).sum::<usize>() % 4];
            ui.painter().circle_filled(
                rect.center(),
                self.size * 0.5,
                c.surface.lerp_to_gamma(accent, 0.22),
            );
            ui.painter().text(
                rect.center(),
                Align2::CENTER_CENTER,
                initials(self.name),
                FontId::proportional(self.size * 0.36),
                c.text,
            );
        }
        r.on_hover_text(self.name)
    }
}

/// A compact participant list with a count for omitted names.
pub struct AvatarGroup<'a> {
    names: &'a [&'a str],
    limit: usize,
}
impl<'a> AvatarGroup<'a> {
    /// Show up to four profiles by default.
    pub fn new(names: &'a [&'a str]) -> Self {
        Self { names, limit: 4 }
    }
    /// Set the visible profile limit.
    pub fn limit(mut self, limit: usize) -> Self {
        self.limit = limit;
        self
    }
}
impl Widget for AvatarGroup<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 4.;
            for name in self.names.iter().take(self.limit) {
                ui.add(Avatar::new(name).size(34.));
            }
            if let Some(hidden) = self.names.get(self.limit..).filter(|rest| !rest.is_empty()) {
                ui.label(Type::Label.text(format!("+{}", hidden.len())))
                    .on_hover_ui(|ui| {
                        for &name in hidden {
                            ui.label(name);
                        }
                    });
            }
        })
        .response
    }
}

/// A toggleable filter chip.
pub struct Chip<'a> {
    selected: &'a mut bool,
    label: &'a str,
}
impl<'a> Chip<'a> {
    /// Bind an independent boolean filter.
    pub fn new(selected: &'a mut bool, label: &'a str) -> Self {
        Self { selected, label }
    }
}
impl Widget for Chip<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let mut r = ui.add(
            egui::Button::selectable(*self.selected, self.label)
                .corner_radius(30)
                .min_size(egui::vec2(0., 28.)),
        );
        if r.clicked() {
            *self.selected = !*self.selected;
            r.mark_changed();
        }
        r
    }
}

/// A compact category label with optional removal.
pub struct Tag<'a> {
    label: &'a str,
    removable: bool,
}
impl<'a> Tag<'a> {
    /// Create a passive tag.
    pub fn new(label: &'a str) -> Self {
        Self {
            label,
            removable: false,
        }
    }
    /// Turn the tag into a remove action. Handle response.clicked() to update the collection.
    pub fn removable(mut self) -> Self {
        self.removable = true;
        self
    }
}
impl Widget for Tag<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        if self.removable {
            ui.add(
                Button::new(self.label)
                    .icon(Lucide::X)
                    .variant(Variant::Secondary)
                    .size(Size::Small),
            )
            .on_hover_text(format!("Remove {}", self.label))
        } else {
            let t = Theme::current(ui);
            egui::Frame::new()
                .fill(t.colors.elevated)
                .corner_radius(5)
                .inner_margin(egui::Margin::symmetric(8, 4))
                .show(ui, |ui| ui.label(Type::Label.text(self.label)))
                .inner
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn initials_use_the_first_and_last_names() {
        assert_eq!(initials("  αθηνά  Κ. Δήμου  "), "ΑΔ");
        assert_eq!(initials("李"), "李");
        assert_eq!(initials(" "), "?");
    }
}
