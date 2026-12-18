# 08. Data models: structs and methods

[Español](../es/08_data_models.md) · [English](../en/08_data_models.md)

## What you will learn

A `struct` groups named fields. `impl` defines behavior. `&self` borrows the instance and `&mut self` allows mutation. `Self` represents the type of the block.

## Step by step

1. Open the [example](../../examples/08_data_models.rs) and read its operations from top to bottom.
2. Before running it, predict the output and explain each assertion.
3. Run the command and compare the result with your prediction.
4. Modify the example using the exercise and run it again.

```sh
cargo run --example 08_data_models
```

```rust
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
```

## Practice

Add a priority to the task and a method to change it.

Explain in your own words what changed and which compiler message helped you. You do not need to get it right on the first try.

[← Index](../../README.en.md) · [Next →](09_enums_match.md)
