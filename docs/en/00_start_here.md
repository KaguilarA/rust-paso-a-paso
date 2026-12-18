# 00. Rust from zero: reading and running code

[Español](../es/00_start_here.md) · [English](00_start_here.md)

## What Rust is

Rust is a compiled programming language: you write code in `.rs` files and the compiler turns it into an executable for a platform. Before execution, it checks types and rules for accessing data. Compiler errors must be fixed before an executable can be produced.

A variable gives a value a name. A type defines valid values and operations. A function groups instructions and can return a result. You do not need to master these ideas before starting: you will practice them one at a time.

## The tools

- **rustup** installs and manages versions of Rust tools.
- **rustc** is the compiler.
- **Cargo** manages projects, builds, dependencies, examples, and tests.
- **rustfmt** formats code through `cargo fmt`.
- **Clippy** detects issues and suggests improvements through `cargo clippy`.

Install Rust from [rustup](https://rustup.rs/), open a terminal, and enter the repository directory:

```powershell
# Change directory; this is PowerShell, not Rust.
cd C:\Users\kevin\Repositories\rust-paso-a-paso
# Check that the tools are available.
rustc --version
cargo --version
# Compile and run just the first lesson.
cargo run --example leccion1_variables
```

`--example` selects a file in `example/` by its target name registered in `Cargo.toml`. Each example has its own `main`: these are independent programs. This repository has no default program for `cargo run` without arguments.

## Your first program, symbol by symbol

```rust
// A comment explains code; it is not an executable instruction.
fn main() {
    // let creates a binding between a name and a value.
    let greeting = "Hello, Rust";
    // ! marks a macro; {greeting} inserts the value and println! adds a newline.
    println!("{greeting}");
} // This brace closes the body of main.
```

`fn` means function; `main` is the name Rust looks for to start this executable. Parentheses `()` contain parameters; here they are empty. Braces `{}` group the body. A semicolon `;` ends a statement. Double quotes delimit text. Indentation helps reading; braces determine blocks.

## Syntax dictionary

| Symbol | How to read it | Example |
| --- | --- | --- |
| `//`, `/* ... */` | Line or block comment | `// explanation` |
| `///`, `//!` | Documentation for an item or the enclosing module | `//! Module guide` |
| `let`, `mut` | Create a binding; allow it to change | `let mut count = 0;` |
| `:`, `->` | Type of a parameter/field/binding; return type | `fn size(x: i32) -> i32` |
| `=`, `==` | Assign; compare equality | `count = 2;`, `count == 2` |
| `()`, `{}`, `[]` | Arguments or tuples; blocks; arrays or indices, depending on context | `add(1, 2)`, `[1, 2]` |
| `;` | End a statement and discard its expression value | `let x = 1;` |
| `.`, `::` | Access a field/method; follow a path or associated function | `text.len()`, `String::from("hi")` |
| `&`, `&mut`, `*` | Borrow, borrow exclusively, dereference; `*` also multiplies in context | `&text`, `&mut text`, `*counter += 1` |
| `!` | Macro after a name; negation before a boolean | `println!("hi")`, `!ready` |
| `<T>`, `::<T>` | Type parameter; explicit type argument in an expression | `Vec<i32>`, `parse::<u16>()` |
| `=>`, `?` | Match arm; early error propagation for Result | `Ok(x) => x`, `parse()?` |
| `..`, `..=` | Range excluding or including its final endpoint | `0..3`, `1..=3` |
| `\|value\|` | Parameter of a closure, an anonymous function | `\|x\| x + 1` |
| `'a` | Lifetime name, not a quoted character | `&'a str` |

Symbols depend on context: `{}` inside a formatting string does not open a program block. Read the words first, then the delimiters.

## Statements, expressions, and scope

An expression produces a value, such as `2 + 3`. A statement such as `let total = 2 + 3;` performs an action. A block can return its final expression if it does not end with `;`; this is why functions may have no `return` keyword. `()` is also the unit type: it represents the absence of a useful result.

A local binding is available within its scope, usually from its declaration to the end of the block. When the scope ends, resources of values it owns are released, unless ownership has moved elsewhere. Later lessons cover ownership and borrowing with dedicated examples.

## Reading an error

1. Read the first error and its `file:line:column` location.
2. Inspect the underlined code and expected/found types.
3. Read `help` and `note` messages as clues, not changes to accept without understanding.
4. Fix one cause and run `cargo check --all-targets` again.
5. For a code such as E0382, consult `rustc --explain E0382`.

Try removing `mut` in the first lesson and see why reassignment fails. Restore it afterward. A compilation error happens before execution; a panic happens during execution, for example when an assertion fails.

## What each file does

- `Cargo.toml`: package name, edition, and configuration; this is TOML, not Rust.
- `Cargo.lock`: versions resolved by Cargo; generated rather than edited as a lesson.
- `rust-toolchain.toml`: selects the project’s channel and tools.
- `src/lib.rs`: library root; here it points you to the examples.
- `example/leccionN_tema/_tema.rs`: independent programs with comments in both languages.
- `example/leccionN_topic/_topic.md` and `_<topic>.en.md`: Spanish and English guides next to code; `docs/` keeps the introduction and learning log.
- `.github/workflows/ci.yml`: checks GitHub runs; this is YAML.
- `target/`: build output; ignored by Git.

## Teaching with this repository

Read a signature or declaration aloud. Explain the type and who owns or borrows each value as those concepts appear. Predict the outcome before running. Change one thing at a time and use the compiler to check your explanation. ES and EN lines explain the same operation: they are not two separate instructions.

[Index](../../README.en.md) · [First lesson →](../../example/leccion1_variables/_variables.en.md)
