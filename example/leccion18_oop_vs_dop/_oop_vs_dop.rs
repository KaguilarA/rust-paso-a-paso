// ES: OOP y composición — _oop_vs_dop.md
// EN: OOP and composition — _oop_vs_dop.en.md

// ES: Este módulo oculta campos y expone operaciones: encapsulación sin una clase base.
// EN: This module hides fields and exposes operations: encapsulation without a base class.
mod oop {
    pub trait Summary {
        fn summary(&self) -> String;
    }

    pub struct Task {
        title: String,
        completed: bool,
    }

    impl Task {
        pub fn new(title: &str) -> Self {
            Self {
                title: title.to_owned(),
                completed: false,
            }
        }
        // ES: El método modifica estado mediante un préstamo exclusivo; no transfiere propiedad.
        // EN: The method changes state through an exclusive borrow; ownership does not transfer.
        pub fn complete(&mut self) {
            self.completed = true;
        }
    }

    impl Summary for Task {
        fn summary(&self) -> String {
            format!("{}: {}", self.title, self.completed)
        }
    }

    // ES: Composición: el informe contiene una tarea; no hereda de Task.
    // EN: Composition: the report contains a task; it does not inherit from Task.
    pub struct TaskReport {
        task: Task,
    }
    impl TaskReport {
        pub fn new(task: Task) -> Self {
            Self { task }
        }
    }
    impl Summary for TaskReport {
        fn summary(&self) -> String {
            format!("Report / Informe: {}", self.task.summary())
        }
    }
}

// ES: Aquí los datos se separan de las transformaciones; no afirmamos optimizar la caché.
// EN: Here data is separate from transformations; we do not claim cache optimization.
mod data_first {
    pub struct TaskData {
        pub title: String,
        pub completed: bool,
    }
    pub fn complete(task: &mut TaskData) {
        task.completed = true;
    }
    pub fn summary(task: &TaskData) -> String {
        format!("{}: {}", task.title, task.completed)
    }
}

// ES: El genérico usa despacho estático y una restricción de comportamiento.
// EN: The generic uses static dispatch and a behavior constraint.
fn static_summary<T: oop::Summary>(item: &T) -> String {
    item.summary()
}

// ES: dyn permite elegir la implementación en ejecución mediante un trait object prestado.
// EN: dyn allows selecting an implementation at runtime through a borrowed trait object.
fn dynamic_summary(item: &dyn oop::Summary) -> String {
    item.summary()
}

fn main() {
    let mut task = oop::Task::new("Learn Rust");
    task.complete();
    let object_result = static_summary(&task);
    println!("OOP: {}", dynamic_summary(&task));
    // ES: Mover task al informe transfiere propiedad; no es herencia ni copia implícita.
    // EN: Moving task into the report transfers ownership; it is neither inheritance nor an implicit copy.
    let report = oop::TaskReport::new(task);
    println!("{}", dynamic_summary(&report));

    let mut data = data_first::TaskData {
        title: "Learn Rust".to_owned(),
        completed: false,
    };
    data_first::complete(&mut data);
    let data_result = data_first::summary(&data);
    println!("Data first / Datos primero: {data_result}");
    assert_eq!(object_result, data_result);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn object_and_data_styles_have_equivalent_results() {
        let mut object = oop::Task::new("Rust");
        object.complete();
        let mut data = data_first::TaskData {
            title: "Rust".to_owned(),
            completed: false,
        };
        data_first::complete(&mut data);
        assert_eq!(static_summary(&object), data_first::summary(&data));
        assert_eq!(dynamic_summary(&object), "Rust: true");
    }
    #[test]
    fn composition_works_with_the_same_trait() {
        let report = oop::TaskReport::new(oop::Task::new("Rust"));
        assert_eq!(dynamic_summary(&report), "Report / Informe: Rust: false");
    }
}
