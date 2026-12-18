# 01. Variables and mutability

[Español](../es/01_variables.md) · [English](../en/01_variables.md)

## What you will learn

Declare bindings with `let`. Bindings are immutable unless you use `mut`. Shadowing creates a new binding, even with a different type. Constants require an explicit type.

## Step by step

1. Open the [example](../../examples/01_variables.rs) and read its operations from top to bottom.
2. Before running it, predict the output and explain each assertion.
3. Run the command and compare the result with your prediction.
4. Modify the example using the exercise and run it again.

```sh
cargo run --example 01_variables
```

```rust
const LIMIT: u32 = 10;
fn main() {
    let mut count = 1;
    count += 1;
    let label = "Rust";
    let label = label.len();
    assert_eq!(count, 2);
    println!("count={count}, length={label}, limit={LIMIT}");
}
```

## Practice

Change the counter and shadow a string with its length.

Explain in your own words what changed and which compiler message helped you. You do not need to get it right on the first try.

[← Index](../../README.en.md) · [Next →](02_types.md)
