# 06. References and borrowing

[Español](../es/06_borrowing.md) · [English](../en/06_borrowing.md)

## What you will learn

`&T` allows reading without taking ownership. `&mut T` allows mutation. While a mutable reference is active, you cannot have other references to the same value. Borrows end after their last use.

## Step by step

1. Open the [example](../../examples/06_borrowing.rs) and read its operations from top to bottom.
2. Before running it, predict the output and explain each assertion.
3. Run the command and compare the result with your prediction.
4. Modify the example using the exercise and run it again.

```sh
cargo run --example 06_borrowing
```

```rust
fn byte_length(text: &str) -> usize {
    text.len()
}
fn append_mark(text: &mut String) {
    text.push('!');
}
fn main() {
    let mut text = String::from("Rust");
    assert_eq!(byte_length(&text), 4);
    append_mark(&mut text);
    println!("{text}");
}
```

## Practice

Add a function that accepts `&str` and counts its characters with `chars().count()`.

Explain in your own words what changed and which compiler message helped you. You do not need to get it right on the first try.

[← Index](../../README.en.md) · [Next →](07_strings_slices.md)
