# 02. Data types

[Español](../es/02_types.md) · [English](../en/02_types.md)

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
fn main() {
    let age: u8 = 30;
    let price: f64 = 9.5;
    let active: bool = true;
    let initial: char = 'R';
    let pair = (age, active);
    let (years, enabled) = pair;
    let scores: [i32; 3] = [10, 20, 30];
    assert_eq!(scores.len(), 3);
    println!("{years} {enabled} {price} {initial}");
}
```

## Practice

Add a boolean and destructure a three-element tuple.

Explain in your own words what changed and which compiler message helped you. You do not need to get it right on the first try.

[← Index](../../README.en.md) · [Next →](03_functions.md)
