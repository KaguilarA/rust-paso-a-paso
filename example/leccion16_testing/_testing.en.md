# 16. Unit tests

[Español](_testing.md) · [English](_testing.en.md)

[First time using Rust? Read lesson 00](../../docs/en/00_start_here.md). Example comments explain statements and symbols where they appear.

[Lesson execution guide](../../RUNNING.en.md)

## Exactly what this file teaches

This file is a Rust lesson: each example operation maps to an observable learning objective.

| Syntax or block | What you should be able to explain or demonstrate |
| --- | --- |
| `trim(); is_empty(); !` | Define and explain the valid-title rule. |
| `#[cfg(test)]; mod tests` | Separate test code from the regular executable. |
| `use super::valid_title` | Access the parent module’s function from tests. |
| `#[test]; assert!` | Check a valid title and empty input using cargo test. |

For teaching: ask the learner to read code in order, predict its result, and explain the exercise without copying comments. Source code and this guide form one lesson.

## What you will learn

`#[test]` marks a test. `#[cfg(test)]` includes a module only during testing. `assert_eq!` checks results. Test normal and boundary cases; run `cargo test --all-targets` to include examples.

## Step by step

1. Open the [example](_testing.rs) and read its operations from top to bottom.
2. Before running it, predict the output and explain each assertion.
3. Run the command and compare the result with your prediction.
4. Modify the example using the exercise and run it again.

```sh
cargo run --example leccion16_testing
```

```rust
// A small function without side effects is easy to check with known inputs.
fn valid_title(title: &str) -> bool {
    // trim ignores surrounding whitespace; is_empty checks emptiness; ! negates the bool. No ; returns the result.
    !title.trim().is_empty()
}

// fn declares a function; main is the entry point; () means no parameters; { opens its body.
fn main() {
    // assert! requires a true boolean expression; false causes a panic and identifies an unmet expectation.
    assert!(valid_title("Learn Rust"));

    // println! is a macro: ! distinguishes its call from a function. It prints a line; {} formats values, {name} captures a binding, and {:?} uses Debug.
    println!("Run / Ejecuta: cargo test --example leccion16_testing");
}

// Conditional compilation: include this module only when compiling tests.
#[cfg(test)]
// Group tests in a module separate from the example’s regular code.
mod tests {
    // super refers to the parent module; import the function we want to test from there.
    use super::valid_title;

    // This attribute registers the next function as a test for cargo test.
    #[test]
    // The name expresses expected behavior for a valid input.
    fn accepts_a_title() {
        // assert! requires a true boolean expression; false causes a panic and identifies an unmet expectation.
        assert!(valid_title("Rust"));
    }

    // This attribute registers the next function as a test for cargo test.
    #[test]
    // Also test the boundary of an empty string, not just the successful case.
    fn rejects_empty_title() {
        // Empty input must return false; ! inverts it so assert receives true.
        assert!(!valid_title(""));
    }
}
```

## Practice

Add a case for a title containing only whitespace.

Explain in your own words what changed and which compiler message helped you. You do not need to get it right on the first try.

[← Index](../../README.en.md) · [Next: areas →](../leccion17_areas/_areas.en.md)
