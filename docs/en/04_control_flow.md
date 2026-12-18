# 04. Conditions and loops

[Español](../es/04_control_flow.md) · [English](../en/04_control_flow.md)

## What you will learn

`if` requires a boolean and can return a value. `for` traverses iterables. `while` repeats while a condition holds. `loop` continues until `break`.

## Step by step

1. Open the [example](../../examples/04_control_flow.rs) and read its operations from top to bottom.
2. Before running it, predict the output and explain each assertion.
3. Run the command and compare the result with your prediction.
4. Modify the example using the exercise and run it again.

```sh
cargo run --example 04_control_flow
```

```rust
fn main() {
    let mut sum = 0;
    for number in 1..=5 {
        sum += number;
    }
    let label = if sum > 10 { "large" } else { "small" };
    let mut remaining = 2;
    while remaining > 0 {
        remaining -= 1;
    }
    let mut attempts = 0;
    let answer = loop {
        attempts += 1;
        if attempts == 2 {
            break sum * attempts;
        }
    };
    assert_eq!(answer, 30);
    println!("{sum}: {label}, remaining={remaining}");
}
```

## Practice

Sum only the even numbers from 1 to 10.

Explain in your own words what changed and which compiler message helped you. You do not need to get it right on the first try.

[← Index](../../README.en.md) · [Next →](05_ownership.md)
