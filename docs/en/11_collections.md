# 11. Collections

[Español](../es/11_collections.md) · [English](../en/11_collections.md)

[First time using Rust? Read lesson 00](00_start_here.md). Example comments explain statements and symbols where they appear.

## What you will learn

`Vec<T>` stores a sequence that can grow. `HashMap<K, V>` associates keys with values. `get` returns `Option`, and `entry` lets you insert or update an entry.

## Step by step

1. Open the [example](../../examples/11_collections.rs) and read its operations from top to bottom.
2. Before running it, predict the output and explain each assertion.
3. Run the command and compare the result with your prediction.
4. Modify the example using the exercise and run it again.

```sh
cargo run --example 11_collections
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

[← Index](../../README.en.md) · [Next →](12_traits_generics.md)
