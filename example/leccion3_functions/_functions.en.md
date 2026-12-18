# 03. Functions and expressions

[Español](_functions.md) · [English](_functions.en.md)

[First time using Rust? Read lesson 00](../../docs/en/00_start_here.md). Example comments explain statements and symbols where they appear.

[Lesson execution guide](../../RUNNING.en.md)

## Exactly what this file teaches

This file is a Rust lesson: each example operation maps to an observable learning objective.

| Syntax or block | What you should be able to explain or demonstrate |
| --- | --- |
| `fn add(left: i32, right: i32)` | Read a function name, parameters, and their types. |
| `-> i32` | Recognize the return type. |
| `left + right` | Explain implicit return and why adding ; changes the block type. |
| `add(2, 3)` | Follow arguments to the result 5 and check it. |

For teaching: ask the learner to read code in order, predict its result, and explain the exercise without copying comments. Source code and this guide form one lesson.

## What you will learn

Parameters need types. `->` declares the return type. The last expression without a semicolon is the return value. A block can also produce a value.

## Step by step

1. Open the [example](_functions.rs) and read its operations from top to bottom.
2. Before running it, predict the output and explain each assertion.
3. Run the command and compare the result with your prediction.
4. Modify the example using the exercise and run it again.

```sh
cargo run --example leccion3_functions
```

```rust
// Parameters are comma-separated and need types; -> i32 declares the return type.
fn add(left: i32, right: i32) -> i32 {
    // Without ;, this expression is the implicit return. With ; it would produce () and violate the signature.
    left + right
}

// fn declares a function; main is the entry point; () means no parameters; { opens its body.
fn main() {
    // Parentheses call add with two arguments; the return value is stored in total.
    let total = add(2, 3);

    // assert_eq! compares its two arguments and panics if they differ. Here it documents and checks the expected result when main runs.
    assert_eq!(total, 5);

    // println! is a macro: ! distinguishes its call from a function. It prints a line; {} formats values, {name} captures a binding, and {:?} uses Debug.
    println!("2 + 3 = {total}");
}
```

## Practice

Write a function that converts Celsius to Fahrenheit.

Explain in your own words what changed and which compiler message helped you. You do not need to get it right on the first try.

[← Index](../../README.en.md) · [Next →](../leccion4_control_flow/_control_flow.en.md)
