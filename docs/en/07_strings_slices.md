# 07. Strings and slices

[Español](../es/07_strings_slices.md) · [English](../en/07_strings_slices.md)

## What you will learn

`String` owns UTF-8 text and can grow. `&str` is a borrowed text view. `&[T]` is a borrowed sequence view. For text, `len()` counts bytes; a slice boundary must be a valid UTF-8 boundary.

## Step by step

1. Open the [example](../../examples/07_strings_slices.rs) and read its operations from top to bottom.
2. Before running it, predict the output and explain each assertion.
3. Run the command and compare the result with your prediction.
4. Modify the example using the exercise and run it again.

```sh
cargo run --example 07_strings_slices
```

```rust
fn main() {
    let text = String::from("café");
    let view: &str = &text;
    let numbers = [1, 2, 3, 4];
    let middle: &[i32] = &numbers[1..3];
    assert_eq!(view.len(), 5);
    assert_eq!(view.chars().count(), 4);
    assert_eq!(middle, &[2, 3]);
    println!("{view}: {middle:?}");
}
```

## Practice

Compare bytes and characters in "café". Avoid slicing inside é.

Explain in your own words what changed and which compiler message helped you. You do not need to get it right on the first try.

[← Index](../../README.en.md) · [Next →](08_data_models.md)
