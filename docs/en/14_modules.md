# 14. Modules and visibility

[Español](../es/14_modules.md) · [English](../en/14_modules.md)

[First time using Rust? Read lesson 00](00_start_here.md). Example comments explain statements and symbols where they appear.

## What you will learn

`mod` organizes code. Items are private by default; `pub` exposes an API. `use` brings names into scope. A module can also live in another file, for example `src/tasks.rs`.

## Step by step

1. Open the [example](../../examples/14_modules.rs) and read its operations from top to bottom.
2. Before running it, predict the output and explain each assertion.
3. Run the command and compare the result with your prediction.
4. Modify the example using the exercise and run it again.

```sh
cargo run --example 14_modules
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

[← Index](../../README.en.md) · [Next →](15_lifetimes.md)
