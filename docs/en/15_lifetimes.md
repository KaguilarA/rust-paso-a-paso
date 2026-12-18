# 15. Reference lifetimes

[Español](../es/15_lifetimes.md) · [English](../en/15_lifetimes.md)

## What you will learn

Lifetimes describe relationships between references; they do not extend a value’s life. Here the result can only be used while both input borrows remain valid. The compiler often infers lifetimes, but this signature needs annotations.

## Step by step

1. Open the [example](../../examples/15_lifetimes.rs) and read its operations from top to bottom.
2. Before running it, predict the output and explain each assertion.
3. Run the command and compare the result with your prediction.
4. Modify the example using the exercise and run it again.

```sh
cargo run --example 15_lifetimes
```

```rust
fn longer<'a>(left: &'a str, right: &'a str) -> &'a str {
    if left.len() >= right.len() {
        left
    } else {
        right
    }
}
fn main() {
    let first = String::from("Rust");
    let second = String::from("ownership");
    let result = longer(&first, &second);
    assert_eq!(result, "ownership");
    println!("{result}");
}
```

## Practice

Declare a String inside a block and observe why a reference that might point to it cannot be used outside.

Explain in your own words what changed and which compiler message helped you. You do not need to get it right on the first try.

[← Index](../../README.en.md) · [Next →](16_testing.md)
