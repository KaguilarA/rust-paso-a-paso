# 06. References and borrowing

[Español](../es/06_borrowing.md) · [English](../en/06_borrowing.md)

[First time using Rust? Read lesson 00](00_start_here.md). Example comments explain statements and symbols where they appear.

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
// &str borrows a text view; usize is the unsigned integer used for lengths and indices.
fn byte_length(text: &str) -> usize {
    // Returns bytes without taking ownership of the text; no ; returns the result.
    text.len()
}
// &mut borrows exclusive access to mutate the String. Without ->, the function returns ().
fn append_mark(text: &mut String) {
    // push appends a char to the borrowed String; it does not replace its owner.
    text.push('!');
}
// fn declares a function; main is the entry point; () means no parameters; { opens its body.
fn main() {
    // The owner must declare mut to allow a mutable borrow later.
    let mut text = String::from("Rust");
    // &text borrows the String; Rust coerces &String to &str. We can use text again after the call.
    assert_eq!(byte_length(&text), 4);
    // &mut text creates the exclusive borrow during the call; the original String ends up as Rust!.
    append_mark(&mut text);
    // println! is a macro: ! distinguishes its call from a function. It prints a line; {} formats values, {name} captures a binding, and {:?} uses Debug.
    println!("{text}");
}
```

## Practice

Add a function that accepts `&str` and counts its characters with `chars().count()`.

Explain in your own words what changed and which compiler message helped you. You do not need to get it right on the first try.

[← Index](../../README.en.md) · [Next →](07_strings_slices.md)
