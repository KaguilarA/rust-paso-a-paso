# 03. Functions and expressions

[Español](../es/03_functions.md) · [English](../en/03_functions.md)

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
fn add(left: i32, right: i32) -> i32 {
    left + right
}
fn main() {
    let total = add(2, 3);
    assert_eq!(total, 5);
    println!("2 + 3 = {total}");
}
```

## Practice

Write a function that converts Celsius to Fahrenheit.

Explain in your own words what changed and which compiler message helped you. You do not need to get it right on the first try.

[← Index](../../README.en.md) · [Next →](04_control_flow.md)
