# 14. Modules and visibility

[Español](_modules.md) · [English](_modules.en.md)

[First time using Rust? Read lesson 00](../../docs/en/00_start_here.md). Example comments explain statements and symbols where they appear.

[Lesson execution guide](../../RUNNING.en.md)

## Exactly what this file teaches

This file is a Rust lesson: each example operation maps to an observable learning objective.

| Syntax or block | What you should be able to explain or demonstrate |
| --- | --- |
| `mod learning` | Create a namespace. |
| `pub fn greeting` | Expose a function to the parent module. |
| `fn prefix` | Keep an implementation detail private. |
| `use; ::; &'static str` | Import a function and recognize a literal with a static reference. |

For teaching: ask the learner to read code in order, predict its result, and explain the exercise without copying comments. Source code and this guide form one lesson.

## What you will learn

`mod` organizes code. Items are private by default; `pub` exposes an API. `use` brings names into scope. A module can also live in another file, for example `src/tasks.rs`.

## Step by step

1. Open the [example](_modules.rs) and read its operations from top to bottom.
2. Before running it, predict the output and explain each assertion.
3. Run the command and compare the result with your prediction.
4. Modify the example using the exercise and run it again.

```sh
cargo run --example leccion14_modules
```

```rust
// mod creates a namespace; its items are private by default.
mod learning {
    // pub lets the parent module call greeting; name is borrowed text.
    pub fn greeting(name: &str) -> String {
        // The public function can use prefix, which is private within the same module.
        format!("{} {name}", prefix())
    }
    // 'static means the returned reference is valid for the entire program, as this literal is.
    fn prefix() -> &'static str {
        // The string literal can be returned by reference; no String allocation is needed.
        "Hello / Hola"
    }
}

// Import greeting so we can call it without writing learning:: each time.
use learning::greeting;

// fn declares a function; main is the entry point; () means no parameters; { opens its body.
fn main() {
    // assert_eq! compares its two arguments and panics if they differ. Here it documents and checks the expected result when main runs.
    assert_eq!(greeting("Rust"), "Hello / Hola Rust");

    // println! is a macro: ! distinguishes its call from a function. It prints a line; {} formats values, {name} captures a binding, and {:?} uses Debug.
    println!("{}", greeting("Rust"));
}
```

## Practice

Move the module into a separate file in a project created with `cargo new`.

Explain in your own words what changed and which compiler message helped you. You do not need to get it right on the first try.

[← Index](../../README.en.md) · [Next →](../leccion15_lifetimes/_lifetimes.en.md)
