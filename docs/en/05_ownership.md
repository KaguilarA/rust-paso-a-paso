# 05. Ownership and moves

[Español](../es/05_ownership.md) · [English](../en/05_ownership.md)

[First time using Rust? Read lesson 00](00_start_here.md). Example comments explain statements and symbols where they appear.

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
// fn declares a function; main is the entry point; () means no parameters; { opens its body.
fn main() {
    // String owns text that can grow; :: accesses from, an associated function that creates the value.
    let original = String::from("Rust");
    // Ownership of the String moves; original can no longer be used. The content is not cloned.
    let moved = original;
    // println!("{original}"); // E0382: value moved / valor movido
    // . calls a method; clone creates another copy of the text with independent ownership.
    let cloned = moved.clone();
    // This integer is i32 and implements Copy, unlike String.
    let number = 42;
    // Copy keeps both bindings usable after this assignment.
    let copied = number;
    // assert_eq! compares its two arguments and panics if they differ. Here it documents and checks the expected result when main runs.
    assert_eq!(moved, cloned);
    // println! is a macro: ! distinguishes its call from a function. It prints a line; {} formats values, {name} captures a binding, and {:?} uses Debug.
    println!("{moved}, {cloned}, {number}, {copied}");
}
```

## Practice

Try printing `original` after the move, read the error, then use `clone` before the move.

Explain in your own words what changed and which compiler message helped you. You do not need to get it right on the first try.

[← Index](../../README.en.md) · [Next →](06_borrowing.md)
