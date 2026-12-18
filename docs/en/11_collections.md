# 11. Collections

[Español](../es/11_collections.md) · [English](../en/11_collections.md)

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
use std::collections::HashMap;
fn main() {
    let mut topics = vec!["variables", "functions"];
    topics.push("ownership");
    let mut counts = HashMap::new();
    for topic in &topics {
        *counts.entry(*topic).or_insert(0) += 1;
    }
    assert_eq!(counts.get("ownership"), Some(&1));
    println!("{topics:?}");
}
```

## Practice

Count how many times each word appears in a list.

Explain in your own words what changed and which compiler message helped you. You do not need to get it right on the first try.

[← Index](../../README.en.md) · [Next →](12_traits_generics.md)
