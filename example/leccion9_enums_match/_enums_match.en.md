# 09. Enums and pattern matching

[Español](_enums_match.md) · [English](_enums_match.en.md)

[First time using Rust? Read lesson 00](../../docs/en/00_start_here.md). Example comments explain statements and symbols where they appear.

[Lesson execution guide](../../RUNNING.en.md)

## Exactly what this file teaches

This file is a Rust lesson: each example operation maps to an observable learning objective.

| Syntax or block | What you should be able to explain or demonstrate |
| --- | --- |
| `enum Status` | Represent alternative states with a custom type. |
| `InProgress(u8)` | Attach data to a variant and distinguish a type from domain validation. |
| `match; =>` | Cover every variant and return a String from each arm. |
| `InProgress(percent)` | Extract variant data using a pattern. |

For teaching: ask the learner to read code in order, predict its result, and explain the exercise without copying comments. Source code and this guide form one lesson.

## What you will learn

An `enum` expresses alternatives and each variant can carry different data. `match` must cover every possibility. This model prevents meaningless states.

## Step by step

1. Open the [example](_enums_match.rs) and read its operations from top to bottom.
2. Before running it, predict the output and explain each assertion.
3. Run the command and compare the result with your prediction.
4. Modify the example using the exercise and run it again.

```sh
cargo run --example leccion9_enums_match
```

```rust
// enum defines alternative variants; a value belongs to only one variant at a time.
enum Status {
    // Variant without data: represents a pending task.
    Pending,
    // This variant carries a u8; the type allows 0..=255 and does not automatically validate a 0..=100 percentage.
    InProgress(u8),
    // Another variant without data: represents a completed task.
    Done,
}

// Receives Status by value: the call takes ownership because we did not implement Copy.
fn describe(status: Status) -> String {
    // match inspects the variant; the compiler requires covering every possibility.
    match status {
        // :: selects the variant; => separates this arm’s pattern from its result.
        Status::Pending => "pending".to_owned(),
        // The pattern extracts the contained data into percent; the arm produces a String.
        Status::InProgress(percent) => format!("{percent}%"),
        // Every arm produces the same type, String, so match has one consistent type.
        Status::Done => "done".to_owned(),
    }
}

// fn declares a function; main is the entry point; () means no parameters; { opens its body.
fn main() {
    // assert_eq! compares its two arguments and panics if they differ. Here it documents and checks the expected result when main runs.
    assert_eq!(describe(Status::Pending), "pending");

    // assert_eq! compares its two arguments and panics if they differ. Here it documents and checks the expected result when main runs.
    assert_eq!(describe(Status::Done), "done");

    // println! is a macro: ! distinguishes its call from a function. It prints a line; {} formats values, {name} captures a binding, and {:?} uses Debug.
    println!("{}", describe(Status::InProgress(50)));
}
```

## Practice

Add a `Cancelled` variant and update the match.

Explain in your own words what changed and which compiler message helped you. You do not need to get it right on the first try.

[← Index](../../README.en.md) · [Next →](../leccion10_option_result/_option_result.en.md)
