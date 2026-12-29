use egui_exekias::prelude::{History, Messages};
#[derive(Clone, PartialEq)]
pub struct Task {
    pub id: usize,
    pub title: String,
    pub lane: usize,
}
#[derive(Clone, Copy)]
pub struct Move {
    pub id: usize,
    pub lane: usize,
}
pub struct Board {
    pub tasks: History<Vec<Task>>,
    pub draft: String,
    next: usize,
}
impl Default for Board {
    fn default() -> Self {
        let sample = [
            ("Photograph the red-figure vase", 0),
            ("Prepare gallery map", 0),
            ("Review loan agreements", 0),
            ("Translate object labels", 1),
            ("Install display lighting", 1),
            ("Confirm exhibition dates", 2),
            ("Approve the floor plan", 2),
        ];
        let tasks = sample
            .into_iter()
            .enumerate()
            .map(|(id, (title, lane))| Task {
                id,
                title: title.into(),
                lane,
            })
            .collect();
        Self {
            tasks: History::new(tasks, 64),
            draft: String::new(),
            next: sample.len(),
        }
    }
}
impl Board {
    pub fn add(&mut self) {
        let title = self.draft.trim();
        if !title.is_empty() {
            self.tasks.edit(|tasks| {
                tasks.push(Task {
                    id: self.next,
                    title: title.to_owned(),
                    lane: 0,
                })
            });
            self.draft.clear();
            self.next += 1;
        }
    }
    pub fn move_task(&mut self, action: Move) {
        if action.lane >= 3 {
            return;
        }
        self.tasks.edit(|tasks| {
            if let Some(task) = tasks.iter_mut().find(|t| t.id == action.id) {
                task.lane = action.lane;
            }
        });
    }
}
pub fn messages() -> Messages {
    let mut catalog = Messages::new("en");
    for (key, english, greek) in [
        ("title", "Exhibition planning", "Σχεδιασμός έκθεσης"),
        ("todo", "To do", "Εκκρεμότητες"),
        ("doing", "In progress", "Σε εξέλιξη"),
        ("done", "Complete", "Έτοιμα"),
        ("add", "Add task", "Προσθήκη"),
        ("new", "New task", "Νέα εργασία"),
        ("undo", "Undo", "Αναίρεση"),
        ("redo", "Redo", "Επανάληψη"),
        ("previous", "Previous column", "Προηγούμενη στήλη"),
        ("next", "Next column", "Επόμενη στήλη"),
        ("copy", "Copy task", "Αντιγραφή εργασίας"),
        ("drop", "Drop a task here", "Σύρετε μια εργασία εδώ"),
        (
            "hint",
            "Drag a task or use the arrows to move it.",
            "Σύρετε μια εργασία ή χρησιμοποιήστε τα βέλη.",
        ),
        (
            "progress",
            "{done} of {total} complete",
            "Έτοιμα {done} από {total}",
        ),
    ] {
        catalog.add("en", [(key, english)]);
        catalog.add("el", [(key, greek)]);
    }
    catalog
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn moving_and_branching_preserve_unique_ids() {
        let mut board = Board::default();
        board.move_task(Move { id: 0, lane: 2 });
        assert_eq!(board.tasks.current()[0].lane, 2);
        board.tasks.undo();
        assert_eq!(board.tasks.current()[0].lane, 0);
        board.draft = " New ".into();
        board.add();
        let id = board.tasks.current().last().unwrap().id;
        assert!(!board.tasks.can_redo());
        board.tasks.undo();
        board.draft = "Replacement".into();
        board.add();
        assert_ne!(id, board.tasks.current().last().unwrap().id);
    }
}
