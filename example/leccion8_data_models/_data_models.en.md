# 08. Data models: structs and methods

[Español](_data_models.md) · [English](_data_models.en.md)

[First time using Rust? Read lesson 00](../../docs/en/00_start_here.md). Example comments explain statements and symbols where they appear.

[Lesson execution guide](../../RUNNING.en.md)

## Exactly what this file teaches

This file is a Rust lesson: each example operation maps to an observable learning objective.

| Syntax or block | What you should be able to explain or demonstrate |
| --- | --- |
| `struct Task` | Group title and completed in a data model. |
| `impl; Self; Task::new` | Distinguish an associated function from a method with self. |
| `&mut self; complete` | Change task state through a mutable borrow. |
| `&self; summary; format!` | Read state and return a new String without moving its fields. |

For teaching: ask the learner to read code in order, predict its result, and explain the exercise without copying comments. Source code and this guide form one lesson.

## What you will learn

A `struct` groups named fields. `impl` defines behavior. `&self` borrows the instance and `&mut self` allows mutation. `Self` represents the type of the block.

## Step by step

1. Open the [example](_data_models.rs) and read its operations from top to bottom.
2. Before running it, predict the output and explain each assertion.
3. Run the command and compare the result with your prediction.
4. Modify the example using the exercise and run it again.

```sh
cargo run --example leccion8_data_models
```

```rust
// #[...] is an attribute; derive(Debug) generates the implementation for formatting the value with {:?}.
#[derive(Debug)]
// struct defines a custom type; each field has a name and type inside the braces.
struct Task {
    // This field owns its text; a comma separates fields and may also appear after the last one.
    title: String,
    // A bool represents whether the task is complete; strings such as "yes" or "no" are unnecessary.
    completed: bool,
}

// impl groups associated functions and methods for Task.
impl Task {
    // new is a conventional name, not a keyword; without self it is an associated function. Self means Task.
    fn new(title: &str) -> Self {
        // Construct an instance of the current type by supplying its field values.
        Self {
            // to_owned copies the borrowed &str into an owned String to store in the task.
            title: title.to_owned(),
            // The new task starts incomplete; this is its initial state.
            completed: false,
        }
    }

    // &mut self borrows the instance with permission to mutate its fields.
    fn complete(&mut self) {
        // self is the current instance; . accesses the field and = assigns another value.
        self.completed = true;
    }

    // &self borrows for reading; the result is a new String owned by the caller.
    fn summary(&self) -> String {
        // format! creates a String without printing it; each {} uses the next argument in order.
        format!("{}: {}", self.title, self.completed)
    }
}

// fn declares a function; main is the entry point; () means no parameters; { opens its body.
fn main() {
    // Task::new calls the associated function; mut permits calling complete afterward.
    let mut task = Task::new("Learn Rust");

    // The dot call automatically borrows task as &mut self.
    task.complete();

    // assert! requires a true boolean expression; false causes a panic and identifies an unmet expectation.
    assert!(task.completed);

    // println! is a macro: ! distinguishes its call from a function. It prints a line; {} formats values, {name} captures a binding, and {:?} uses Debug.
    println!("{}", task.summary());
}
```

## Practice

Add a priority to the task and a method to change it.

Explain in your own words what changed and which compiler message helped you. You do not need to get it right on the first try.

[← Index](../../README.en.md) · [Next →](../leccion9_enums_match/_enums_match.en.md)
