mod model;
mod view;
pub use egui_extras::{Column as TableColumn, TableBuilder as Table};
pub use model::*;
pub use view::*;

#[cfg(test)]
mod tests;
