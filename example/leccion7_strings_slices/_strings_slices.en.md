# 07. Strings and slices

[Español](_strings_slices.md) · [English](_strings_slices.en.md)

[First time using Rust? Read lesson 00](../../docs/en/00_start_here.md). Example comments explain statements and symbols where they appear.

[Lesson execution guide](../../RUNNING.en.md)

## Exactly what this file teaches

This file is a Rust lesson: each example operation maps to an observable learning objective.

| Syntax or block | What you should be able to explain or demonstrate |
| --- | --- |
| `String; &str` | Distinguish text ownership from a borrowed view. |
| `len(); chars().count()` | Explain why café has five bytes and four char values. |
| `&[i32]; 1..3` | Construct a slice with an exclusive endpoint. |
| `assert_eq!(middle, &[2, 3])` | Check which elements the slice includes without copying them into another array. |

For teaching: ask the learner to read code in order, predict its result, and explain the exercise without copying comments. Source code and this guide form one lesson.

## What you will learn

`String` owns UTF-8 text and can grow. `&str` is a borrowed text view. `&[T]` is a borrowed sequence view. For text, `len()` counts bytes; a slice boundary must be a valid UTF-8 boundary.

## Step by step

1. Open the [example](_strings_slices.rs) and read its operations from top to bottom.
2. Before running it, predict the output and explain each assertion.
3. Run the command and compare the result with your prediction.
4. Modify the example using the exercise and run it again.

```sh
cargo run --example leccion7_strings_slices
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

[← Index](../../README.en.md) · [Next →](../leccion8_data_models/_data_models.en.md)
