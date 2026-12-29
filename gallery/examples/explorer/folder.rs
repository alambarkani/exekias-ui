use egui_exekias::prelude::*;
use std::path::{Path, PathBuf};

pub struct Folder {
    pub grid: GridModel,
    pub path: PathBuf,
    pub local: bool,
    children: Vec<Option<PathBuf>>,
}

impl Folder {
    pub fn load(local: bool, path: PathBuf) -> std::io::Result<Self> {
        #[cfg(not(target_arch = "wasm32"))]
        if local {
            return Self::read_dir(path);
        }
        let items = match path.to_str() {
            Some("Drawings") => vec![("Plan.svg", Some(8250)), ("Profile.svg", Some(9538))],
            Some("Photographs") => vec![
                ("Detail.jpg", Some(320158)),
                ("Front.jpg", Some(559101)),
                ("Reverse.jpg", Some(621058)),
            ],
            Some("Reports") => vec![
                ("Condition.pdf", Some(35840)),
                ("Inventory.csv", Some(8421)),
            ],
            _ => vec![
                ("Drawings", None),
                ("Photographs", None),
                ("Reports", None),
                ("Amphora.glb", Some(6482950)),
                ("Catalogue.csv", Some(25612)),
                ("Exhibition.pdf", Some(922810)),
                ("Labels.json", Some(4612)),
                ("Notes.md", Some(1536)),
                ("Provenance.txt", Some(2085)),
                ("References.bib", Some(7931)),
            ],
        };
        Ok(Self::new(
            local,
            path,
            items
                .into_iter()
                .map(|(name, size)| (PathBuf::from(name), size)),
        ))
    }
    #[cfg(not(target_arch = "wasm32"))]
    fn read_dir(path: PathBuf) -> std::io::Result<Self> {
        let mut items = Vec::new();
        for item in std::fs::read_dir(&path)? {
            let item = item?;
            let metadata = item.metadata()?;
            if metadata.is_dir() || metadata.is_file() {
                items.push((
                    PathBuf::from(item.file_name()),
                    metadata.is_file().then_some(metadata.len()),
                ));
            }
        }
        items.sort_by(|(a, x), (b, y)| x.is_some().cmp(&y.is_some()).then_with(|| a.cmp(b)));
        Ok(Self::new(true, path, items))
    }
    fn new(
        local: bool,
        path: PathBuf,
        items: impl IntoIterator<Item = (PathBuf, Option<u64>)>,
    ) -> Self {
        let mut children = Vec::new();
        let rows = items.into_iter().map(|(name, size)| {
            children.push(size.is_none().then(|| path.join(&name)));
            let kind = if size.is_none() {
                "Folder".to_owned()
            } else {
                name.extension()
                    .and_then(|s| s.to_str())
                    .unwrap_or("File")
                    .to_ascii_uppercase()
            };
            [
                name.to_string_lossy().into_owned(),
                kind,
                size.map_or_else(|| "—".to_owned(), |s| s.to_string()),
            ]
        });
        let mut grid = GridModel::new(["Name", "Kind", "Bytes"], rows).numeric_column(2);
        grid.select(0, SelectionMode::Replace);
        Self {
            grid,
            local,
            path,
            children,
        }
    }
    pub fn child(&self, index: usize) -> Option<&Path> {
        self.children.get(index)?.as_deref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn local_folder_lists_metadata_and_keeps_source_paths() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let folder = Folder::load(true, root.clone()).unwrap();
        let find = |name: &str| {
            (0..folder.grid.len())
                .find(|&i| folder.grid.row(i).unwrap()[0] == name)
                .unwrap()
        };
        assert_eq!(
            folder.child(find("examples")),
            Some(root.join("examples").as_path())
        );
        let manifest = find("Cargo.toml");
        assert!(folder.child(manifest).is_none());
        assert_eq!(
            folder.grid.row(manifest).unwrap()[2],
            root.join("Cargo.toml")
                .metadata()
                .unwrap()
                .len()
                .to_string()
        );
    }
    #[test]
    fn filtered_folder_opens_by_source_index() {
        let mut folder = Folder::load(false, PathBuf::new()).unwrap();
        folder.grid.set_filter("reports");
        let next = folder.child(folder.grid.visible()[0]).unwrap();
        let reports = Folder::load(false, next.to_owned()).unwrap();
        assert_eq!(reports.grid.len(), 2);
        assert!(reports.child(0).is_none());
    }
}
