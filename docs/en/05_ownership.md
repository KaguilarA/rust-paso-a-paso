# 05. Ownership and moves

[Español](../es/05_ownership.md) · [English](../en/05_ownership.md)

## What you will learn

Each value has an owner. Assigning a `String` to another binding moves ownership; the old binding can no longer be used. `clone` explicitly copies the data. Types such as `i32` implement `Copy`.

## Step by step

1. Open the [example](../../examples/05_ownership.rs) and read its operations from top to bottom.
2. Before running it, predict the output and explain each assertion.
3. Run the command and compare the result with your prediction.
4. Modify the example using the exercise and run it again.

```sh
cargo run --example 05_ownership
```

```rust
fn main() {
    let original = String::from("Rust");
    let moved = original;
    // println!("{original}"); // E0382: value moved / valor movido
    let cloned = moved.clone();
    let number = 42;
    let copied = number;
    assert_eq!(moved, cloned);
    println!("{moved}, {cloned}, {number}, {copied}");
}
```

## Practice

Try printing `original` after the move, read the error, then use `clone` before the move.

Explain in your own words what changed and which compiler message helped you. You do not need to get it right on the first try.

[← Index](../../README.en.md) · [Next →](06_borrowing.md)
