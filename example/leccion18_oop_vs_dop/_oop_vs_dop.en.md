# 18. OOP versus DOP in Rust

[Español](_oop_vs_dop.md) · [English](_oop_vs_dop.en.md)

Rust supports several OOP ideas: a `struct` holds state, `impl` provides methods, modules control privacy, and traits describe shared behavior. It has no class inheritance. Saying “Rust has no OOP and only uses DOP” is therefore inaccurate. [OOP in the official book](https://doc.rust-lang.org/book/ch18-00-oop.html).

## How Rust works with OOP

| Need | Rust tool | In this example |
| --- | --- | --- |
| State and operations | `struct` + `impl` | Task and complete(&mut self) |
| Encapsulation | Private fields, modules, and a public API | main cannot write task.completed |
| Behavioral interface | `trait` and explicit implementation | Summary for Task and TaskReport |
| Static polymorphism | Generics with bounds | static_summary<T: Summary> |
| Dynamic polymorphism | `&dyn Trait` reference | dynamic_summary(&dyn Summary) |
| Reuse without inheritance | Composition and delegation | TaskReport holds Task and uses its summary |
| Known alternatives | `enum` and `match` | Closed alternatives; practiced in lesson 9 |

An `impl` does not create an “is-a” relationship between structs. Traits do not inherit fields. A trait may require other traits without creating a class hierarchy. Privacy is module-based rather than an object permission system. Trait objects used with `dyn` must be compatible with dynamic dispatch; not every trait is. [Characteristics and differences](https://doc.rust-lang.org/book/ch18-01-what-is-oo.html).

Ownership still applies to methods: `&self` borrows for reading, `&mut self` borrows for mutation, and by-value `self` consumes or moves an instance unless Copy applies. Here completing borrows a task, while constructing TaskReport moves it. Adopting an object-oriented style does not introduce an implicit garbage collector.

## OOP versus DOP: a design alternative

Here DOP means **data-oriented programming**: explicit data structures with separate transformations. The term has several uses; it is neither mandatory in Rust nor a universal classification. It also does not automatically mean functional programming or data-oriented design for memory/cache optimization.

In `oop`, a task hides fields and offers methods. In `data_first`, TaskData exposes data and complete/summary functions operate on it. Both produce the same result, and a test checks that equivalence. The second approach reduces the need for object hierarchies, but exposed fields may allow changes that break invariants: separating data does not validate the domain on its own.

| Decision | An object style helps when… | A data-first style helps when… |
| --- | --- | --- |
| Invariants | An API must control state changes | Explicit transformations have clear validation |
| Alternatives | Traits provide interchangeable behavior | An enum describes known cases processed with match |
| Processing | Operations center on individual entities | Clear pipelines process collections of data |
| Reuse | Composition connects services and responsibilities | Reusable functions operate on simple structures |

These approaches can be combined. “Traditional” does not identify one correct style, and replacing methods with functions does not promise faster code. This lesson is not a benchmark. In actual projects compare clarity, invariants, extensibility, ownership, and performance measurements where relevant.

## Run and teach

```sh
cargo run --example leccion18_oop_vs_dop
```

Identify who owns state, who changes it, and which contract allows replacing behavior. Predict output and explain why the service or report holds another value rather than inheriting from it.

```rust
// This module hides fields and exposes operations: encapsulation without a base class.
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
        // The method changes state through an exclusive borrow; ownership does not transfer.
        pub fn complete(&mut self) {
            self.completed = true;
        }
    }

    impl Summary for Task {
        fn summary(&self) -> String {
            format!("{}: {}", self.title, self.completed)
        }
    }

    // Composition: the report contains a task; it does not inherit from Task.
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

// Here data is separate from transformations; we do not claim cache optimization.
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

// The generic uses static dispatch and a behavior constraint.
fn static_summary<T: oop::Summary>(item: &T) -> String {
    item.summary()
}

// dyn allows selecting an implementation at runtime through a borrowed trait object.
fn dynamic_summary(item: &dyn oop::Summary) -> String {
    item.summary()
}

fn main() {
    let mut task = oop::Task::new("Learn Rust");
    task.complete();
    let object_result = static_summary(&task);
    println!("OOP: {}", dynamic_summary(&task));
    // Moving task into the report transfers ownership; it is neither inheritance nor an implicit copy.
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
```

## Practice

Add another implementation without changing the consumer. Compare it with a function transforming explicit data; describe which invariants each design protects.

[README](../../README.en.md) · [Execution guide](../../RUNNING.en.md)
