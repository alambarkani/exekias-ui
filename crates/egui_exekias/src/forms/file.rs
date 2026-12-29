use crate::{Button, Variant, icons::Lucide};
use egui::{Response, Ui, Widget};
pub use rfd::FileHandle;

/// A chosen handle and any in-flight browser dialog. Keep this in application state.
#[derive(Default)]
pub struct FileSelection {
    /// Last chosen file. Cancelling a dialog preserves this value.
    pub file: Option<FileHandle>,
    #[cfg(target_arch = "wasm32")]
    pending: Option<std::sync::mpsc::Receiver<Option<FileHandle>>>,
}
/// Single-file chooser. No file contents are read by the widget.
pub struct FilePicker<'a> {
    selection: &'a mut FileSelection,
    label: &'a str,
}
impl<'a> FilePicker<'a> {
    /// Bind a selection to a labeled browse button.
    pub fn new(selection: &'a mut FileSelection, label: &'a str) -> Self {
        Self { selection, label }
    }
}
impl Widget for FilePicker<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        ui.vertical(|ui| {
            let mut r = ui.add(
                Button::new(self.label)
                    .variant(Variant::Secondary)
                    .icon(Lucide::FolderOpen),
            );
            #[cfg(not(target_arch = "wasm32"))]
            if r.clicked()
                && let Some(path) = rfd::FileDialog::new().pick_file()
            {
                self.selection.file = Some(path.into());
                r.mark_changed();
            }
            #[cfg(target_arch = "wasm32")]
            {
                if r.clicked() {
                    let (tx, rx) = std::sync::mpsc::channel();
                    self.selection.pending = Some(rx);
                    let ctx = ui.ctx().clone();
                    wasm_bindgen_futures::spawn_local(async move {
                        let file = rfd::AsyncFileDialog::new().pick_file().await;
                        let _ = tx.send(file);
                        ctx.request_repaint();
                    });
                }
                if let Some(rx) = &self.selection.pending
                    && let Ok(result) = rx.try_recv()
                {
                    self.selection.pending = None;
                    if let Some(file) = result {
                        self.selection.file = Some(file);
                        r.mark_changed();
                    }
                }
            }
            if let Some(file) = &self.selection.file {
                ui.label(file.file_name());
            } else {
                ui.weak("No file selected");
            }
            r
        })
        .inner
    }
}
