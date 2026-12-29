pub struct Task {
    pub id: usize,
    pub title: String,
    pub done: bool,
}
pub struct Project {
    pub tasks: Vec<Task>,
    next_id: usize,
}
impl Project {
    pub fn sample() -> Self {
        let mut project = Self {
            tasks: Vec::new(),
            next_id: 0,
        };
        for (title, done) in [
            ("Define the color palette", true),
            ("Prepare icon exports", true),
            ("Review navigation patterns", true),
            ("Check keyboard shortcuts", false),
            ("Verify narrow layouts", false),
            ("Write release notes", false),
        ] {
            project.add(title.into());
            project.tasks.last_mut().unwrap().done = done;
        }
        project
    }
    pub fn add(&mut self, title: String) {
        self.tasks.push(Task {
            id: self.next_id,
            title,
            done: false,
        });
        self.next_id += 1;
    }
    pub fn completed(&self) -> usize {
        self.tasks.iter().filter(|t| t.done).count()
    }
    pub fn remove_completed(&mut self) {
        self.tasks.retain(|task| !task.done);
    }
}
