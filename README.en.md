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

[Guide to running each lesson](RUNNING.en.md). Each `example/leccionN_topic/` folder groups `_topic.rs`, `_topic.md`, and `_topic.en.md`; each lesson guide details its teaching objectives.

## Getting started

Install Rust with [rustup](https://rustup.rs/). From the repository root:

```sh
cargo run --example leccion1_variables
cargo check --all-targets
cargo test --all-targets
```

Follow the lessons in order. Read, predict the output, run, change something, and explain the result. Assertions in each `main` run with `cargo run`; `cargo test` runs functions marked with `#[test]`.

## Learning path

| Step | Topic | Example |
| --- | --- | --- |
| 01 | [Variables and mutability](example/leccion1_variables/_variables.en.md) | [_variables.rs](example/leccion1_variables/_variables.rs) |
| 02 | [Data types](example/leccion2_types/_types.en.md) | [_types.rs](example/leccion2_types/_types.rs) |
| 03 | [Functions and expressions](example/leccion3_functions/_functions.en.md) | [_functions.rs](example/leccion3_functions/_functions.rs) |
| 04 | [Conditions and loops](example/leccion4_control_flow/_control_flow.en.md) | [_control_flow.rs](example/leccion4_control_flow/_control_flow.rs) |
| 05 | [Ownership and moves](example/leccion5_ownership/_ownership.en.md) | [_ownership.rs](example/leccion5_ownership/_ownership.rs) |
| 06 | [References and borrowing](example/leccion6_borrowing/_borrowing.en.md) | [_borrowing.rs](example/leccion6_borrowing/_borrowing.rs) |
| 07 | [Strings and slices](example/leccion7_strings_slices/_strings_slices.en.md) | [_strings_slices.rs](example/leccion7_strings_slices/_strings_slices.rs) |
| 08 | [Data models: structs and methods](example/leccion8_data_models/_data_models.en.md) | [_data_models.rs](example/leccion8_data_models/_data_models.rs) |
| 09 | [Enums and pattern matching](example/leccion9_enums_match/_enums_match.en.md) | [_enums_match.rs](example/leccion9_enums_match/_enums_match.rs) |
| 10 | [Missing values and errors](example/leccion10_option_result/_option_result.en.md) | [_option_result.rs](example/leccion10_option_result/_option_result.rs) |
| 11 | [Collections](example/leccion11_collections/_collections.en.md) | [_collections.rs](example/leccion11_collections/_collections.rs) |
| 12 | [Traits and generics](example/leccion12_traits_generics/_traits_generics.en.md) | [_traits_generics.rs](example/leccion12_traits_generics/_traits_generics.rs) |
| 13 | [Iterators and closures](example/leccion13_iterators_closures/_iterators_closures.en.md) | [_iterators_closures.rs](example/leccion13_iterators_closures/_iterators_closures.rs) |
| 14 | [Modules and visibility](example/leccion14_modules/_modules.en.md) | [_modules.rs](example/leccion14_modules/_modules.rs) |
| 15 | [Reference lifetimes](example/leccion15_lifetimes/_lifetimes.en.md) | [_lifetimes.rs](example/leccion15_lifetimes/_lifetimes.rs) |
| 16 | [Unit tests](example/leccion16_testing/_testing.en.md) | [_testing.rs](example/leccion16_testing/_testing.rs) |
| 17 | [Exercise: shape areas](example/leccion17_areas/_areas.en.md) | [_areas.rs](example/leccion17_areas/_areas.rs) |
| 18 | [OOP versus DOP](example/leccion18_oop_vs_dop/_oop_vs_dop.en.md) | [_oop_vs_dop.rs](example/leccion18_oop_vs_dop/_oop_vs_dop.rs) |
| 19 | [Memory and Drop](example/leccion19_memory/_memory.en.md) | [_memory.rs](example/leccion19_memory/_memory.rs) |

## Practical exercise: areas

Select **1: square, 2: triangle, 3: circle, or 4: rectangle** in a terminal menu and enter its dimensions. It validates finite, strictly positive numbers, retries invalid input, and calculates the area using `f64` and π. The [step-by-step guide](example/leccion17_areas/_areas.en.md) includes formulas, expected results, and challenges.

```sh
cargo run --example leccion17_areas
cargo test --example leccion17_areas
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

## Object orientation

[OOP versus DOP in Rust](example/leccion18_oop_vs_dop/_oop_vs_dop.en.md) explains encapsulation, polymorphism, and composition with language-specific examples and limitations.

## Memory and resources

[Garbage collection and memory cleanup](MEMORY.en.md) explains what the runtime does and what you must release explicitly.
