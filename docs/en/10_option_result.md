# 10. Missing values and errors

[Español](../es/10_option_result.md) · [English](../en/10_option_result.md)

## What you will learn

`Option<T>` represents presence or absence. `Result<T, E>` represents success or failure. `?` returns an error early from a compatible function. Use `match` to handle both cases without panicking.

## Step by step

1. Open the [example](../../examples/10_option_result.rs) and read its operations from top to bottom.
2. Before running it, predict the output and explain each assertion.
3. Run the command and compare the result with your prediction.
4. Modify the example using the exercise and run it again.

```sh
cargo run --example 10_option_result
```

```rust
fn double(input: &str) -> Result<u32, std::num::ParseIntError> {
    let value = input.parse::<u16>()?;
    Ok(u32::from(value) * 2)
}
fn main() {
    let items = ["Rust"];
    match items.get(1) {
        Some(item) => println!("{item}"),
        None => println!("No item / Sin elemento"),
    }
    assert_eq!(double("21"), Ok(42));
    assert!(double("oops").is_err());
    match double("21") {
        Ok(value) => println!("{value}"),
        Err(error) => println!("Error: {error}"),
    }
}
```

## Practice

Try empty input, a negative number, and a nonnumeric value.

Explain in your own words what changed and which compiler message helped you. You do not need to get it right on the first try.

[← Index](../../README.en.md) · [Next →](11_collections.md)
