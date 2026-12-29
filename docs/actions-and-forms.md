# Actions and forms

Run `cargo run -p exekias-gallery -- "Range Slider"` to open a specific native gallery page. The inspector edits labels and availability. Preview input values remain local to the demo and are omitted from saved settings and snippets.

![Range slider preview](range-slider.png)

## Actions

| Control | Behavior |
| --- | --- |
| Button, IconButton | Check `clicked()` and use `loading(true)` to block duplicate activation. |
| ToggleButton | Bind a boolean and check `changed()`. |
| ButtonGroup | Bind the index of a mutually exclusive action. |
| SplitButton | Call `show(ui)`. Check `primary.clicked()` and `alternative` independently. |
| FloatingActionButton | Use `ui.add` inline or `show(ctx, id)` to anchor it in the bottom right. |
| Link | The host opens the URL. Enable eframe's links feature. |
| CopyButton | The host processes the clipboard command. The icon confirms the request. |

## Inputs and choices

Use the [settings example](../gallery/examples/settings.rs) for a complete editable draft, validation, save and discard flow. Run it with `cargo run -p exekias-gallery --example settings`.

- TextInput, TextArea, PasswordInput and SearchInput borrow a String. Password input starts masked. Escape clears the search field.
- NumberInput and Slider accept an inclusive range of a numeric type. RangeSlider binds two ordered f32 endpoints with editable min and max values.
- Checkbox and Switch bind one boolean. RadioGroup, Select and ComboBox bind a zero-based index. Keep option order stable. Enter accepts the first filtered combobox result.
- MultiSelect borrows parallel flag and label slices. Only matching pairs are shown.
- ColorPicker binds an egui Color32. TimePicker edits a 24-hour hour/minute pair.
- TagInput takes a vector of strings and a separate draft. Enter commits a unique trimmed value. Click a tag to remove it.
- OtpInput filters input to ASCII digits and keeps leading zeroes. Set the maximum length with `digits` and validate completeness before submitting.
- Wrap a widget in `Field` to show supporting text and an error. Rebuild `Validation` from current values on each pass. The first failing rule per key supplies the message. Use `ui.add_enabled` for individual widgets or `ui.add_enabled_ui` around a whole form.

## Optional pickers

Enable `calendar` for DatePicker and its reexported civil Date. Enable `file-dialog` for FilePicker and FileSelection. Both features are off by default and enabled in the gallery.

```toml
egui_exekias = { path = "../egui_library/crates/egui_exekias", features = ["calendar", "file-dialog"] }
```

Keep FileSelection alive across frames. Desktop opens a modal file chooser. The browser dispatches an asynchronous request and updates the selection on a later frame. Cancellation preserves the prior handle. The widget never reads file contents. Access the selected handle through `selection.file.as_ref()`. Browser handles do not expose a filesystem path.

![Workspace settings](settings.png)
