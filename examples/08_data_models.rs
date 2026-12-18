// ES: Modelos de datos: structs y métodos — docs/es/08_data_models.md
// EN: Data models: structs and methods — docs/en/08_data_models.md

#[derive(Debug)]
struct Task {
    title: String,
    completed: bool,
}
impl Task {
    fn new(title: &str) -> Self {
        Self {
            title: title.to_owned(),
            completed: false,
        }
    }
    fn complete(&mut self) {
        self.completed = true;
    }
    fn summary(&self) -> String {
        format!("{}: {}", self.title, self.completed)
    }
}
fn main() {
    let mut task = Task::new("Learn Rust");
    task.complete();
    assert!(task.completed);
    println!("{}", task.summary());
}
