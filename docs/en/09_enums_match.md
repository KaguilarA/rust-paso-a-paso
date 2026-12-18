# 09. Enums and pattern matching

[Español](../es/09_enums_match.md) · [English](../en/09_enums_match.md)

## What you will learn

An `enum` expresses alternatives and each variant can carry different data. `match` must cover every possibility. This model prevents meaningless states.

## Step by step

1. Open the [example](../../examples/09_enums_match.rs) and read its operations from top to bottom.
2. Before running it, predict the output and explain each assertion.
3. Run the command and compare the result with your prediction.
4. Modify the example using the exercise and run it again.

```sh
cargo run --example 09_enums_match
```

```rust
enum Status {
    Pending,
    InProgress(u8),
    Done,
}
fn describe(status: Status) -> String {
    match status {
        Status::Pending => "pending".to_owned(),
        Status::InProgress(percent) => format!("{percent}%"),
        Status::Done => "done".to_owned(),
    }
}
fn main() {
    assert_eq!(describe(Status::Pending), "pending");
    assert_eq!(describe(Status::Done), "done");
    println!("{}", describe(Status::InProgress(50)));
}
```

## Practice

Add a `Cancelled` variant and update the match.

Explain in your own words what changed and which compiler message helped you. You do not need to get it right on the first try.

[← Index](../../README.en.md) · [Next →](10_option_result.md)
