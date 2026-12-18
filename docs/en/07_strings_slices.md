# 07. Strings and slices

[Español](../es/07_strings_slices.md) · [English](../en/07_strings_slices.md)

[First time using Rust? Read lesson 00](00_start_here.md). Example comments explain statements and symbols where they appear.

## What you will learn

`String` owns UTF-8 text and can grow. `&str` is a borrowed text view. `&[T]` is a borrowed sequence view. For text, `len()` counts bytes; a slice boundary must be a valid UTF-8 boundary.

## Step by step

1. Open the [example](../../examples/07_strings_slices.rs) and read its operations from top to bottom.
2. Before running it, predict the output and explain each assertion.
3. Run the command and compare the result with your prediction.
4. Modify the example using the exercise and run it again.

```sh
cargo run --example 07_strings_slices
```

```rust
// fn declares a function; main is the entry point; () means no parameters; { opens its body.
fn main() {
    // In UTF-8, é uses two bytes; the whole text has five bytes and four char values.
    let text = String::from("café");
    // A borrowed view does not copy the text and cannot outlive the String it points to.
    let view: &str = &text;
    // The array has four elements; its indices are 0, 1, 2, and 3.
    let numbers = [1, 2, 3, 4];
    // &[i32] is a borrowed slice; 1..3 includes indices 1 and 2, not 3.
    let middle: &[i32] = &numbers[1..3];
    // assert_eq! compares its two arguments and panics if they differ. Here it documents and checks the expected result when main runs.
    assert_eq!(view.len(), 5);
    // chars iterates Unicode scalar values, not necessarily complete visual characters (graphemes).
    assert_eq!(view.chars().count(), 4);
    // assert_eq! compares its two arguments and panics if they differ. Here it documents and checks the expected result when main runs.
    assert_eq!(middle, &[2, 3]);
    // println! is a macro: ! distinguishes its call from a function. It prints a line; {} formats values, {name} captures a binding, and {:?} uses Debug.
    println!("{view}: {middle:?}");
}
```

## Practice

Compare bytes and characters in "café". Avoid slicing inside é.

Explain in your own words what changed and which compiler message helped you. You do not need to get it right on the first try.

[← Index](../../README.en.md) · [Next →](08_data_models.md)
