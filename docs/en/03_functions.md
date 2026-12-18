# 03. Functions and expressions

[Español](../es/03_functions.md) · [English](../en/03_functions.md)

[First time using Rust? Read lesson 00](00_start_here.md). Example comments explain statements and symbols where they appear.

## What you will learn

Parameters need types. `->` declares the return type. The last expression without a semicolon is the return value. A block can also produce a value.

## Step by step

1. Open the [example](../../examples/03_functions.rs) and read its operations from top to bottom.
2. Before running it, predict the output and explain each assertion.
3. Run the command and compare the result with your prediction.
4. Modify the example using the exercise and run it again.

```sh
cargo run --example 03_functions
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

[← Index](../../README.en.md) · [Next →](04_control_flow.md)
