# 11. Collections

[Español](_collections.md) · [English](_collections.en.md)

[First time using Rust? Read lesson 00](../../docs/en/00_start_here.md). Example comments explain statements and symbols where they appear.

[Lesson execution guide](../../RUNNING.en.md)

## Exactly what this file teaches

This file is a Rust lesson: each example operation maps to an observable learning objective.

| Syntax or block | What you should be able to explain or demonstrate |
| --- | --- |
| `vec!; push` | Create a growable sequence. |
| `HashMap; use` | Import and build a mapping from keys to counters. |
| `for topic in &topics` | Iterate without consuming the Vec. |
| `entry; or_insert; *` | Break down a counter update and check it with get. |

For teaching: ask the learner to read code in order, predict its result, and explain the exercise without copying comments. Source code and this guide form one lesson.

## What you will learn

`Vec<T>` stores a sequence that can grow. `HashMap<K, V>` associates keys with values. `get` returns `Option`, and `entry` lets you insert or update an entry.

## Step by step

1. Open the [example](_collections.rs) and read its operations from top to bottom.
2. Before running it, predict the output and explain each assertion.
3. Run the command and compare the result with your prediction.
4. Modify the example using the exercise and run it again.

```sh
cargo run --example leccion11_collections
```

```rust
// use brings HashMap into scope; std is the standard library and :: separates path segments.
use std::collections::HashMap;

// fn declares a function; main is the entry point; () means no parameters; { opens its body.
fn main() {
    // vec! constructs a growable Vec; here it contains &str views of literals.
    let mut topics = vec!["variables", "functions"];
    // push appends an element and needs mutable access to the Vec.
    topics.push("ownership");

    // Rust infers HashMap<&str, i32> from the operations that follow.
    let mut counts = HashMap::new();
    // Iterate by borrowing the Vec so we keep it; each topic is &&str.

    for topic in &topics {
        // *topic obtains &str; entry looks up the key; or_insert(0) returns &mut i32; the outer * mutates that counter.
        *counts.entry(*topic).or_insert(0) += 1;
    }

    // assert_eq! compares its two arguments and panics if they differ. Here it documents and checks the expected result when main runs.
    assert_eq!(counts.get("ownership"), Some(&1));

    // println! is a macro: ! distinguishes its call from a function. It prints a line; {} formats values, {name} captures a binding, and {:?} uses Debug.
    println!("{topics:?}");
}
```

## Practice

Count how many times each word appears in a list.

Explain in your own words what changed and which compiler message helped you. You do not need to get it right on the first try.

[← Index](../../README.en.md) · [Next →](../leccion12_traits_generics/_traits_generics.en.md)
