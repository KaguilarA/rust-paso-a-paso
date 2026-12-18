# 12. Traits and generics

[Español](../es/12_traits_generics.md) · [English](../en/12_traits_generics.md)

## What you will learn

A trait defines shared behavior. Generics let you reuse code across types. A bound such as `T: Summary` requires that behavior at compile time.

## Step by step

1. Open the [example](../../examples/12_traits_generics.rs) and read its operations from top to bottom.
2. Before running it, predict the output and explain each assertion.
3. Run the command and compare the result with your prediction.
4. Modify the example using the exercise and run it again.

```sh
cargo run --example 12_traits_generics
```

```rust
trait Summary {
    fn summary(&self) -> String;
}
struct Lesson {
    title: String,
}
impl Summary for Lesson {
    fn summary(&self) -> String {
        format!("Lesson: {}", self.title)
    }
}
fn display<T: Summary>(item: &T) {
    println!("{}", item.summary());
}
fn main() {
    let lesson = Lesson {
        title: "Traits".to_owned(),
    };
    assert_eq!(lesson.summary(), "Lesson: Traits");
    display(&lesson);
}
```

## Practice

Implement `Summary` for a second type.

Explain in your own words what changed and which compiler message helped you. You do not need to get it right on the first try.

[← Index](../../README.en.md) · [Next →](13_iterators_closures.md)
