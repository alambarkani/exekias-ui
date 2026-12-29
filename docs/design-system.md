# Design system

Obsidian, Porcelain, Midnight and Graphite share semantic roles. Use `Theme::current(ui).colors` in custom controls. Apply local styles with `ui.with_theme(Theme::light(), |ui| { ui.primary_button("Save"); })`.

| Scale | Logical points |
| --- | --- |
| Spacing | 2, 4, 8, 12, 16, 24, 32, 48 |
| Control heights | 24, 28, 36, 44, 52 |
| Display and headings | 32, 26, 22, 18 |
| Body, button, label, caption, code | 14, 14, 13, 12, 13 |
| Checkbox, button, card radii | 4, 6, 10 |

Comfortable density uses the base scale. Compact uses 85% and Spacious uses 125% for control heights and shared spacing. The primary indigo is darkened to #5658DE for legible white labels. Focus and feedback tokens vary by scheme.

Use Type helpers to select Inter weights and JetBrains Mono for code. The gallery uses a terracotta Lucide Amphora as its mark. For motion use the 80, 120, 180, 250 and 300 ms durations in `motion::DURATIONS`. Honor the active theme's reduced-motion setting.
