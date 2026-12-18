# 01. Variables and mutability

[Español](_variables.md) · [English](_variables.en.md)

[First time using Rust? Read lesson 00](../../docs/en/00_start_here.md). Example comments explain statements and symbols where they appear.

[Lesson execution guide](../../RUNNING.en.md)

## Exactly what this file teaches

This file is a Rust lesson: each example operation maps to an observable learning objective.

| Syntax or block | What you should be able to explain or demonstrate |
| --- | --- |
| `const LIMIT: u32` | Distinguish a constant from a local binding and read the u32 annotation. |
| `let mut count; +=` | Explain why count can change and demonstrate the error after removing mut. |
| `let label = label.len()` | Identify shadowing and the change from &str to usize. |
| `assert_eq!; println!` | Check count = 2 and print values with interpolation. |

For teaching: ask the learner to read code in order, predict its result, and explain the exercise without copying comments. Source code and this guide form one lesson.

## What you will learn

Declare bindings with `let`. Bindings are immutable unless you use `mut`. Shadowing creates a new binding, even with a different type. Constants require an explicit type.

## Step by step

1. Open the [example](_variables.rs) and read its operations from top to bottom.
2. Before running it, predict the output and explain each assertion.
3. Run the command and compare the result with your prediction.
4. Modify the example using the exercise and run it again.

```sh
cargo run --example leccion1_variables
```

```rust
// const defines a constant; : u32 requires a 32-bit unsigned integer; = assigns the value; ; ends the declaration.
const LIMIT: u32 = 10;

// fn declares a function; main is the entry point; () means no parameters; { opens its body.
fn main() {
    // let creates a binding; mut allows reassignment. Here Rust infers i32 for the integer.
    let mut count = 1;
    // += adds and stores the result: equivalent to count = count + 1.
    count += 1;

    // Double quotes create a string literal of type &str; label is immutable.
    let label = "Rust";

    // Shadowing: a new let hides the earlier binding; label is now usize and holds the byte length.
    let label = label.len();

    // assert_eq! compares its two arguments and panics if they differ. Here it documents and checks the expected result when main runs.
    assert_eq!(count, 2);

    // println! is a macro: ! distinguishes its call from a function. It prints a line; {} formats values, {name} captures a binding, and {:?} uses Debug.
    println!("count={count}, length={label}, limit={LIMIT}");
}
```

## Practice

Change the counter and shadow a string with its length.

Explain in your own words what changed and which compiler message helped you. You do not need to get it right on the first try.

[← Index](../../README.en.md) · [Next →](../leccion2_types/_types.en.md)
