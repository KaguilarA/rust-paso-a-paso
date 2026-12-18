# 16. Unit tests

[Español](../es/16_testing.md) · [English](../en/16_testing.md)

## What you will learn

`#[test]` marks a test. `#[cfg(test)]` includes a module only during testing. `assert_eq!` checks results. Test normal and boundary cases; run `cargo test --all-targets` to include examples.

## Step by step

1. Open the [example](../../examples/16_testing.rs) and read its operations from top to bottom.
2. Before running it, predict the output and explain each assertion.
3. Run the command and compare the result with your prediction.
4. Modify the example using the exercise and run it again.

```sh
cargo run --example 16_testing
```

```rust
fn valid_title(title: &str) -> bool {
    !title.trim().is_empty()
}
fn main() {
    assert!(valid_title("Learn Rust"));
    println!("Run / Ejecuta: cargo test --example 16_testing");
}
#[cfg(test)]
mod tests {
    use super::valid_title;
    #[test]
    fn accepts_a_title() {
        assert!(valid_title("Rust"));
    }
    #[test]
    fn rejects_empty_title() {
        assert!(!valid_title(""));
    }
}
```

## Practice

Add a case for a title containing only whitespace.

Explain in your own words what changed and which compiler message helped you. You do not need to get it right on the first try.

[← Index](../../README.en.md)
