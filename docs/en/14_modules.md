# 14. Modules and visibility

[Español](../es/14_modules.md) · [English](../en/14_modules.md)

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
mod learning {
    pub fn greeting(name: &str) -> String {
        format!("{} {name}", prefix())
    }
    fn prefix() -> &'static str {
        "Hello / Hola"
    }
}
use learning::greeting;
fn main() {
    assert_eq!(greeting("Rust"), "Hello / Hola Rust");
    println!("{}", greeting("Rust"));
}
```

## Practice

Move the module into a separate file in a project created with `cargo new`.

Explain in your own words what changed and which compiler message helped you. You do not need to get it right on the first try.

[← Index](../../README.en.md) · [Next →](15_lifetimes.md)
