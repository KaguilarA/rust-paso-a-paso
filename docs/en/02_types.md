# 02. Data types

[Español](../es/02_types.md) · [English](../en/02_types.md)

[First time using Rust? Read lesson 00](00_start_here.md). Example comments explain statements and symbols where they appear.

## What you will learn

Rust infers many types. Use annotations to make a choice explicit. Tuples combine types; arrays have a fixed length and elements of one type.

## Step by step

1. Open the [example](../../examples/02_types.rs) and read its operations from top to bottom.
2. Before running it, predict the output and explain each assertion.
3. Run the command and compare the result with your prediction.
4. Modify the example using the exercise and run it again.

```sh
cargo run --example 02_types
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

[← Index](../../README.en.md) · [Next →](03_functions.md)
