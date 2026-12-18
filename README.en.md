# Rust paso a paso 🦀

[Español](README.md) · [English](README.en.md)

Learning Rust in public and explaining each concept through small examples. This repository is my practice notebook: I study, experiment, and share what I understand along the way. These lessons are a starting point for practice, not a claim of mastery.

Each topic has a Spanish Markdown file, an English Markdown file, and a shared runnable Rust file. No external dependencies.

Start with [Rust from zero](docs/en/00_start_here.md): tools, syntax, your first program, and reading errors. Every example includes ES/EN comments; each lesson shows commented code in its own language.

## What is Rust?

Rust is a general-purpose language for native programs, from command-line tools and services to systems software. It combines static types with ownership and borrowing: the compiler checks who may use or modify a value. Memory management does not require a garbage collector. [Official introduction](https://www.rust-lang.org/), [ownership](https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html).

Compilation transforms code before execution. In this repository, Cargo invokes the compiler and runs examples. Rust can also target WebAssembly; that does not give its programs direct access to the browser DOM in the same way as JavaScript.

## Rust compared with other languages

This table describes common models; implementations and tools can vary.

| Language | Types and execution | Memory and what changes when moving to Rust |
| --- | --- | --- |
| **Rust** | Static types with inference; usually compiles to native code. | Ownership, borrowing, and resource cleanup at the end of their lifetime; no mandatory GC. The compiler checks reference restrictions. |
| **JavaScript (JS)** | Dynamic types; an engine, such as in a browser or Node.js, executes it and may use JIT. | Garbage collection. Rust requires compatible types and attention to ownership and borrowing; changing syntax alone is insufficient. |
| **TypeScript (TS)** | Adds static checking to the JS ecosystem; normally transforms into JavaScript and erases its types. | Keeps JS execution and memory behavior. A TS interface does not validate external data at runtime; Rust also requires input and business-rule validation. |
| **Java** | Static types; typically compiles to bytecode executed by the JVM, using interpretation/JIT. | Uses GC for objects. Rust does not organize everything through classes: it uses structs, enums, methods, and traits without class inheritance. |
| **C / C++** | Static types and typical native compilation. | C commonly requires manual management; C++ provides RAII and smart pointers. Rust adds compile-time borrow checks to prevent many memory errors in safe code. |
| **Python** | Dynamic types; typically runs through an interpreter. Annotations are not automatic runtime checks. | Automatic memory management. Compared with short scripts, Rust requires more explicit decisions and compilation in exchange for control and static checks. |

Sources: [JS execution](https://developer.mozilla.org/en-US/docs/Web/JavaScript), [erased TS types](https://www.typescriptlang.org/docs/handbook/2/basic-types.html), [JVM](https://dev.java/learn/jvm/), [Java GC](https://dev.java/learn/jvm/tool/garbage-collection/java-specifics/), [Python](https://docs.python.org/3/tutorial/), [ownership and other approaches](https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html).

Coming from JS/TS, Rust’s `let` is immutable unless you add `mut`; it does not behave like JavaScript’s `let`. Coming from Java, a `struct` is not a class with inheritance. In Rust, `Option<T>` expresses absence and `Result<T, E>` expresses a potentially failing result; ordinary control flow can handle both with `match` instead of relying on exceptions.

## Rust’s advantages and what they mean

- **Memory safety without mandatory GC:** ownership and borrowing detect many invalid-reference uses during compilation. Resources are released when their lifetimes end; this also happens during execution, not entirely during compilation. [Ownership](https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html).
- **Performance and control:** native compilation and abstractions allow high-level code with little additional overhead. Actual performance depends on algorithms and workload: this area exercise is not a language benchmark. [Rust](https://www.rust-lang.org/).
- **Safer concurrency:** types and ownership help prevent data races in safe code. They do not eliminate deadlocks or all execution-order problems. [Concurrency](https://doc.rust-lang.org/book/ch16-00-concurrency.html), [data races and other races](https://doc.rust-lang.org/nomicon/races.html).
- **Explicit models:** enums, `Option`, and `Result` help describe states and errors; `match` checks variant coverage. Lessons 08–10 practice these tools.
- **Integrated tools:** Cargo, rustfmt, Clippy, and the test system provide a common workflow for building, formatting, and checking examples, as demonstrated here.

Learning Rust takes time: ownership, lifetimes, and compiler errors may feel unfamiliar. Compilation and each domain’s ecosystem matter too. JS/TS offers direct browser integration for web interfaces; Java and Python have their own strengths. Choosing Rust depends on the project, team, and requirements; it is not always faster or more suitable.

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
| 17 | [Exercise: shape areas](docs/en/17_areas.md) | [17_areas.rs](examples/17_areas.rs) |

## Practical exercise: areas

Select **1: square, 2: triangle, 3: circle, or 4: rectangle** in a terminal menu and enter its dimensions. It validates finite, strictly positive numbers, retries invalid input, and calculates the area using `f64` and π. The [step-by-step guide](docs/en/17_areas.md) includes formulas, expected results, and challenges.

```sh
cargo run --example 17_areas
cargo test --example 17_areas
```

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
