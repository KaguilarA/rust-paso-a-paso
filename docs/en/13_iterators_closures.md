# 13. Iterators and closures

[Español](../es/13_iterators_closures.md) · [English](../en/13_iterators_closures.md)

## What you will learn

A closure is an anonymous function that can capture its environment. Iterator adapters such as `filter` and `map` are lazy: a consumer such as `collect` or `sum` performs the work.

## Step by step

1. Open the [example](../../examples/13_iterators_closures.rs) and read its operations from top to bottom.
2. Before running it, predict the output and explain each assertion.
3. Run the command and compare the result with your prediction.
4. Modify the example using the exercise and run it again.

```sh
cargo run --example 13_iterators_closures
```

```rust
fn main() {
    let numbers = [1, 2, 3, 4, 5];
    let factor = 3;
    let result: Vec<i32> = numbers
        .iter()
        .copied()
        .filter(|number| number % 2 == 0)
        .map(|number| number * factor)
        .collect();
    assert_eq!(result, vec![6, 12]);
    println!("{result:?}");
}
```

## Practice

Filter numbers above a threshold captured by a closure.

Explain in your own words what changed and which compiler message helped you. You do not need to get it right on the first try.

[← Index](../../README.en.md) · [Next →](14_modules.md)
