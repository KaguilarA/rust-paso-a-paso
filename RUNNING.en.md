# Running each lesson

[Español](GUIA_EJECUCION.md) · [English](RUNNING.en.md)

## Setup

Install [Rust with rustup](https://rustup.rs/), open a terminal, and enter the repository root containing `Cargo.toml`.

```powershell
cd C:\Users\kevin\Repositories\rust-paso-a-paso
rustc --version
cargo --version
```

The first run builds the example. Run commands from the root rather than a lesson directory. Each `main` is independent.

## Run all 19 lessons

| Lesson and teaching guide | Command from the root |
| --- | --- |
| [01. Variables and mutability](example/leccion1_variables/_variables.en.md) | `cargo run --example leccion1_variables` |
| [02. Data types](example/leccion2_types/_types.en.md) | `cargo run --example leccion2_types` |
| [03. Functions and expressions](example/leccion3_functions/_functions.en.md) | `cargo run --example leccion3_functions` |
| [04. Conditions and loops](example/leccion4_control_flow/_control_flow.en.md) | `cargo run --example leccion4_control_flow` |
| [05. Ownership and moves](example/leccion5_ownership/_ownership.en.md) | `cargo run --example leccion5_ownership` |
| [06. References and borrowing](example/leccion6_borrowing/_borrowing.en.md) | `cargo run --example leccion6_borrowing` |
| [07. Strings and slices](example/leccion7_strings_slices/_strings_slices.en.md) | `cargo run --example leccion7_strings_slices` |
| [08. Data models: structs and methods](example/leccion8_data_models/_data_models.en.md) | `cargo run --example leccion8_data_models` |
| [09. Enums and pattern matching](example/leccion9_enums_match/_enums_match.en.md) | `cargo run --example leccion9_enums_match` |
| [10. Missing values and errors](example/leccion10_option_result/_option_result.en.md) | `cargo run --example leccion10_option_result` |
| [11. Collections](example/leccion11_collections/_collections.en.md) | `cargo run --example leccion11_collections` |
| [12. Traits and generics](example/leccion12_traits_generics/_traits_generics.en.md) | `cargo run --example leccion12_traits_generics` |
| [13. Iterators and closures](example/leccion13_iterators_closures/_iterators_closures.en.md) | `cargo run --example leccion13_iterators_closures` |
| [14. Modules and visibility](example/leccion14_modules/_modules.en.md) | `cargo run --example leccion14_modules` |
| [15. Reference lifetimes](example/leccion15_lifetimes/_lifetimes.en.md) | `cargo run --example leccion15_lifetimes` |
| [16. Unit tests](example/leccion16_testing/_testing.en.md) | `cargo run --example leccion16_testing` |
| [17. Exercise: shape areas](example/leccion17_areas/_areas.en.md) | `cargo run --example leccion17_areas` |
| leccion18_oop_vs_dop | `cargo run --example leccion18_oop_vs_dop` |
| leccion19_memory | `cargo run --example leccion19_memory` |

Lessons 1–16 print results and end without requesting input. Lesson 17 is interactive: enter `1` square, `2` triangle, `3` circle, or `4` rectangle and press Enter. Supply positive dimensions in meters with a decimal dot (such as `2.5`). Invalid input is requested again. It ends after displaying the area; run it again for another calculation.

## Check and test

```sh
cargo check --example leccion1_variables
cargo test --example leccion16_testing
cargo test --example leccion17_areas
cargo test --all-targets
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
```

`cargo check` checks without execution. `cargo run` runs `main`, including its assertions. `cargo test` runs `#[test]` functions: lessons 16 and 17 contain tests; others may report zero tests. Zero tests does not mean their `main` was executed.

## Reading the paths

```text
example/
  leccion1_variables/
    _variables.rs
    _variables.md
    _variables.en.md
  leccion2_types/
    _types.rs
    _types.md
    _types.en.md
```

The folder gives order and topic. The `.rs` contains ES/EN comments; `.md` teaches in Spanish and `.en.md` in English. Each guide specifies exactly what the code teaches, how to read it, and what to practice. Cargo uses `[[example]]` entries in `Cargo.toml`: `name` follows `--example`, and `path` identifies the source file. Do not use `_variables` as the run target or the former numeric names.

## Troubleshooting

- If `Cargo.toml` cannot be found, return to the root.
- If a target is missing, copy its complete name from the table; former commands such as `01_variables` are no longer used.
- If compilation fails, inspect the file and line, fix the error, and rerun.
- If the menu is waiting, type a choice or dimension and press Enter.

[Back to README](README.en.md)
