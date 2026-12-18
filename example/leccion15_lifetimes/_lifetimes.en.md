# 15. Reference lifetimes

[Español](_lifetimes.md) · [English](_lifetimes.en.md)

[First time using Rust? Read lesson 00](../../docs/en/00_start_here.md). Example comments explain statements and symbols where they appear.

[Lesson execution guide](../../RUNNING.en.md)

## Exactly what this file teaches

This file is a Rust lesson: each example operation maps to an observable learning objective.

| Syntax or block | What you should be able to explain or demonstrate |
| --- | --- |
| `<'a>; &'a str` | Read the relationship between input and output references. |
| `longer(&first, &second)` | Borrow two Strings without moving them. |
| `left.len() >= right.len()` | Distinguish byte length from visual length. |
| `result` | Explain why a lifetime annotation does not extend the owner’s life. |

For teaching: ask the learner to read code in order, predict its result, and explain the exercise without copying comments. Source code and this guide form one lesson.

## What you will learn

Lifetimes describe relationships between references; they do not extend a value’s life. Here the result can only be used while both input borrows remain valid. The compiler often infers lifetimes, but this signature needs annotations.

## Step by step

1. Open the [example](_lifetimes.rs) and read its operations from top to bottom.
2. Before running it, predict the output and explain each assertion.
3. Run the command and compare the result with your prediction.
4. Modify the example using the exercise and run it again.

```sh
cargo run --example leccion15_lifetimes
```

```rust
// <'a> declares a lifetime; it ties the returned reference to a period valid for both inputs without extending them.
fn longer<'a>(left: &'a str, right: &'a str) -> &'a str {
    // Compare lengths in bytes; >= includes equality.
    if left.len() >= right.len() {
        // Return the left reference without copying the text or taking ownership.
        left
    // else chooses the alternative when the preceding condition is false.
    } else {
        // Return the other reference; both branches must satisfy the signature’s lifetime.
        right
    }
}

// fn declares a function; main is the entry point; () means no parameters; { opens its body.
fn main() {
    // The first String lives in this main block and retains ownership.
    let first = String::from("Rust");
    // The second String also lives until the end of this block.
    let second = String::from("ownership");
    // Borrow both values; result may only be used while those borrows remain valid.
    let result = longer(&first, &second);

    // assert_eq! compares its two arguments and panics if they differ. Here it documents and checks the expected result when main runs.
    assert_eq!(result, "ownership");

    // println! is a macro: ! distinguishes its call from a function. It prints a line; {} formats values, {name} captures a binding, and {:?} uses Debug.
    println!("{result}");
}
```

## Practice

Declare a String inside a block and observe why a reference that might point to it cannot be used outside.

Explain in your own words what changed and which compiler message helped you. You do not need to get it right on the first try.

[← Index](../../README.en.md) · [Next →](../leccion16_testing/_testing.en.md)
