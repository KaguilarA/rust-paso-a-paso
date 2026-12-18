# Rust paso a paso 🦀

[Español](README.md) · [English](README.en.md)

Learning Rust in public and explaining each concept through small examples. This repository is my practice notebook: I study, experiment, and share what I understand along the way. These lessons are a starting point for practice, not a claim of mastery.

Each topic has a Spanish Markdown file, an English Markdown file, and a shared runnable Rust file. No external dependencies.

Start with [Rust from zero](docs/en/00_start_here.md): tools, syntax, your first program, and reading errors. Every example includes ES/EN comments; each lesson shows commented code in its own language.

## Getting started

Install Rust with [rustup](https://rustup.rs/). From the repository root:

```sh
cargo run --example 01_variables
cargo check --all-targets
cargo test --all-targets
```

Follow the lessons in order. Read, predict the output, run, change something, and explain the result. Assertions in each `main` run with `cargo run`; `cargo test` runs functions marked with `#[test]`.

## Learning path

| Step | Topic | Example |
| --- | --- | --- |
| 01 | [Variables and mutability](docs/en/01_variables.md) | [01_variables.rs](examples/01_variables.rs) |
| 02 | [Data types](docs/en/02_types.md) | [02_types.rs](examples/02_types.rs) |
| 03 | [Functions and expressions](docs/en/03_functions.md) | [03_functions.rs](examples/03_functions.rs) |
| 04 | [Conditions and loops](docs/en/04_control_flow.md) | [04_control_flow.rs](examples/04_control_flow.rs) |
| 05 | [Ownership and moves](docs/en/05_ownership.md) | [05_ownership.rs](examples/05_ownership.rs) |
| 06 | [References and borrowing](docs/en/06_borrowing.md) | [06_borrowing.rs](examples/06_borrowing.rs) |
| 07 | [Strings and slices](docs/en/07_strings_slices.md) | [07_strings_slices.rs](examples/07_strings_slices.rs) |
| 08 | [Data models: structs and methods](docs/en/08_data_models.md) | [08_data_models.rs](examples/08_data_models.rs) |
| 09 | [Enums and pattern matching](docs/en/09_enums_match.md) | [09_enums_match.rs](examples/09_enums_match.rs) |
| 10 | [Missing values and errors](docs/en/10_option_result.md) | [10_option_result.rs](examples/10_option_result.rs) |
| 11 | [Collections](docs/en/11_collections.md) | [11_collections.rs](examples/11_collections.rs) |
| 12 | [Traits and generics](docs/en/12_traits_generics.md) | [12_traits_generics.rs](examples/12_traits_generics.rs) |
| 13 | [Iterators and closures](docs/en/13_iterators_closures.md) | [13_iterators_closures.rs](examples/13_iterators_closures.rs) |
| 14 | [Modules and visibility](docs/en/14_modules.md) | [14_modules.rs](examples/14_modules.rs) |
| 15 | [Reference lifetimes](docs/en/15_lifetimes.md) | [15_lifetimes.rs](examples/15_lifetimes.rs) |
| 16 | [Unit tests](docs/en/16_testing.md) | [16_testing.rs](examples/16_testing.rs) |

## My practice

Use the [learning log](docs/en/learning-log.md) to record actual experiments, questions, and mistakes. Exercises are left open for hands-on learning. Future additions: a command-line task manager, files, concurrency, and async/await.

## Validation

```sh
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
```

GitHub Actions checks formatting, Clippy, tests, and execution of every example.

## References

- [The Rust Programming Language](https://doc.rust-lang.org/book/)
- [Rust by Example](https://doc.rust-lang.org/rust-by-example/)
- [Rust standard library](https://doc.rust-lang.org/std/)
