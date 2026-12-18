# 02. Data types

[Español](_types.md) · [English](_types.en.md)

[First time using Rust? Read lesson 00](../../docs/en/00_start_here.md). Example comments explain statements and symbols where they appear.

[Lesson execution guide](../../RUNNING.en.md)

## Exactly what this file teaches

This file is a Rust lesson: each example operation maps to an observable learning objective.

| Syntax or block | What you should be able to explain or demonstrate |
| --- | --- |
| `u8; f64; bool; char` | Identify scalar types and the difference between single and double quotes. |
| `(age, active)` | Construct a tuple containing different types. |
| `let (years, enabled)` | Destructure the tuple into named bindings. |
| `[i32; 3]; len()` | Distinguish the array type from its values and check its fixed length. |

For teaching: ask the learner to read code in order, predict its result, and explain the exercise without copying comments. Source code and this guide form one lesson.

## What you will learn

Rust infers many types. Use annotations to make a choice explicit. Tuples combine types; arrays have a fixed length and elements of one type.

## Step by step

1. Open the [example](_types.rs) and read its operations from top to bottom.
2. Before running it, predict the output and explain each assertion.
3. Run the command and compare the result with your prediction.
4. Modify the example using the exercise and run it again.

```sh
cargo run --example leccion2_types
```

```rust
// fn declares a function; main is the entry point; () means no parameters; { opens its body.
fn main() {
    // : separates name and type; u8 holds integers from 0 to 255.
    let age: u8 = 30;
    // f64 is a 64-bit floating-point number; many decimals are only represented approximately.
    let price: f64 = 9.5;
    // bool has only two values: true and false; Rust does not automatically turn integers into conditions.
    let active: bool = true;
    // Single quotes delimit a char: one Unicode scalar value, not a String.
    let initial: char = 'R';
    // Parentheses and a comma construct a tuple; its type here is (u8, bool).
    let pair = (age, active);
    // This pattern destructures the tuple into two bindings in the same order.
    let (years, enabled) = pair;
    // [i32; 3] is an array of exactly three integers; the brackets on the right contain its values.
    let scores: [i32; 3] = [10, 20, 30];

    // assert_eq! compares its two arguments and panics if they differ. Here it documents and checks the expected result when main runs.
    assert_eq!(scores.len(), 3);
    // println! is a macro: ! distinguishes its call from a function. It prints a line; {} formats values, {name} captures a binding, and {:?} uses Debug.
    println!("{years} {enabled} {price} {initial}");
}
```

## Practice

Add a boolean and destructure a three-element tuple.

Explain in your own words what changed and which compiler message helped you. You do not need to get it right on the first try.

[← Index](../../README.en.md) · [Next →](../leccion3_functions/_functions.en.md)
