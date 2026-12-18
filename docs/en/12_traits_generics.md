# 12. Traits and generics

[Español](../es/12_traits_generics.md) · [English](../en/12_traits_generics.md)

[First time using Rust? Read lesson 00](00_start_here.md). Example comments explain statements and symbols where they appear.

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
// A trait declares behavior that different types can implement.
trait Summary {
    // This signature requires a read-only method returning String; ; means there is no default body here.
    fn summary(&self) -> String;
}
// This data type will have an implementation of the Summary trait.
struct Lesson {
    // This field owns its text; a comma separates fields and may also appear after the last one.
    title: String,
}
// Implement the Summary contract for Lesson; the method must match the trait signature.
impl Summary for Lesson {
    // &self borrows for reading; the result is a new String owned by the caller.
    fn summary(&self) -> String {
        // Build the lesson description without moving the title out of self.
        format!("Lesson: {}", self.title)
    }
}
// <T: Summary> declares a generic type with a bound; accepts a reference to any T implementing Summary.
fn display<T: Summary>(item: &T) {
    // println! is a macro: ! distinguishes its call from a function. It prints a line; {} formats values, {name} captures a binding, and {:?} uses Debug.
    println!("{}", item.summary());
}
// fn declares a function; main is the entry point; () means no parameters; { opens its body.
fn main() {
    // Instantiate the struct by name; each field must receive a valid value.
    let lesson = Lesson {
        // Convert the &str literal into an owned String for the title field.
        title: "Traits".to_owned(),
    };
    // assert_eq! compares its two arguments and panics if they differ. Here it documents and checks the expected result when main runs.
    assert_eq!(lesson.summary(), "Lesson: Traits");
    // Rust infers T = Lesson; & borrows the lesson to avoid moving it.
    display(&lesson);
}
```

## Practice

Implement `Summary` for a second type.

Explain in your own words what changed and which compiler message helped you. You do not need to get it right on the first try.

[← Index](../../README.en.md) · [Next →](13_iterators_closures.md)
