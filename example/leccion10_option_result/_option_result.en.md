# 10. Missing values and errors

[Español](_option_result.md) · [English](_option_result.en.md)

[First time using Rust? Read lesson 00](../../docs/en/00_start_here.md). Example comments explain statements and symbols where they appear.

[Lesson execution guide](../../RUNNING.en.md)

## Exactly what this file teaches

This file is a Rust lesson: each example operation maps to an observable learning objective.

| Syntax or block | What you should be able to explain or demonstrate |
| --- | --- |
| `Option; Some; None` | Handle a missing lookup without null. |
| `Result; Ok; Err` | Separate success from a conversion error. |
| `parse::<u16>(); ?` | Choose a parse type and propagate errors early. |
| `u32::from(value)` | Widen the type before multiplication and explain why the result fits. |

For teaching: ask the learner to read code in order, predict its result, and explain the exercise without copying comments. Source code and this guide form one lesson.

## What you will learn

`Option<T>` represents presence or absence. `Result<T, E>` represents success or failure. `?` returns an error early from a compatible function. Use `match` to handle both cases without panicking.

## Step by step

1. Open the [example](_option_result.rs) and read its operations from top to bottom.
2. Before running it, predict the output and explain each assertion.
3. Run the command and compare the result with your prediction.
4. Modify the example using the exercise and run it again.

```sh
cargo run --example leccion10_option_result
```

```rust
// Result<T, E> contains Ok(T) or Err(E); :: follows the error type’s path in the standard library.
fn double(input: &str) -> Result<u32, std::num::ParseIntError> {
    // ::<u16> sets the type parse tries to read; ? extracts Ok or returns Err early from double.
    let value = input.parse::<u16>()?;
    // Convert u16 to u32 before multiplying: even 65535 * 2 fits. Ok wraps the success value.
    Ok(u32::from(value) * 2)
}

// fn declares a function; main is the entry point; () means no parameters; { opens its body.
fn main() {
    // There is only one element, at index zero.
    let items = ["Rust"];
    // get uses a zero-based index and returns Option; here it returns None without panicking.
    match items.get(1) {
        // Some contains the found value; item binds it inside this arm.
        Some(item) => println!("{item}"),
        // None represents explicit absence; it is neither null nor an exception.
        None => println!("No item / Sin elemento"),
    }

    // assert_eq! compares its two arguments and panics if they differ. Here it documents and checks the expected result when main runs.
    assert_eq!(double("21"), Ok(42));

    // Invalid input produces Err; is_err returns true and assert checks that result.
    assert!(double("oops").is_err());

    // Handle the result explicitly instead of assuming it always succeeds.
    match double("21") {
        // If the operation succeeded, extract and print its value.
        Ok(value) => println!("{value}"),
        // If it failed, extract and print the error for diagnosis.
        Err(error) => println!("Error: {error}"),
    }
}
```

## Practice

Try empty input, a negative number, and a nonnumeric value.

Explain in your own words what changed and which compiler message helped you. You do not need to get it right on the first try.

[← Index](../../README.en.md) · [Next →](../leccion11_collections/_collections.en.md)
