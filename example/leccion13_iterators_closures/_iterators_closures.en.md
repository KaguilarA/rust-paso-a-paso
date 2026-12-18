# 13. Iterators and closures

[Español](_iterators_closures.md) · [English](_iterators_closures.en.md)

[First time using Rust? Read lesson 00](../../docs/en/00_start_here.md). Example comments explain statements and symbols where they appear.

[Lesson execution guide](../../RUNNING.en.md)

## Exactly what this file teaches

This file is a Rust lesson: each example operation maps to an observable learning objective.

| Syntax or block | What you should be able to explain or demonstrate |
| --- | --- |
| `iter(); copied()` | Move from references to Copy integers without consuming the array. |
| `filter; % 2 == 0` | Select even numbers through a predicate. |
| `map; factor` | Transform values with a closure capturing its environment. |
| `let result: Vec<i32>; collect()` | Explain lazy evaluation and obtain [6, 12]. |

For teaching: ask the learner to read code in order, predict its result, and explain the exercise without copying comments. Source code and this guide form one lesson.

## What you will learn

A closure is an anonymous function that can capture its environment. Iterator adapters such as `filter` and `map` are lazy: a consumer such as `collect` or `sum` performs the work.

## Step by step

1. Open the [example](_iterators_closures.rs) and read its operations from top to bottom.
2. Before running it, predict the output and explain each assertion.
3. Run the command and compare the result with your prediction.
4. Modify the example using the exercise and run it again.

```sh
cargo run --example leccion13_iterators_closures
```

```rust
// fn declares a function; main is the entry point; () means no parameters; { opens its body.
fn main() {
    // This array is the source of values for the iterator chain.
    let numbers = [1, 2, 3, 4, 5];
    // The map closure captures factor through a shared borrow.
    let factor = 3;
    // The annotation tells collect which collection to build at the end of the chain.
    let result: Vec<i32> = numbers
        // iter creates an iterator over &i32 references; it does not traverse the whole array yet.
        .iter()
        // copied turns each &i32 into i32 because i32 implements Copy.
        .copied()
        // |number| declares a closure; % computes the remainder; filter keeps even values. Its predicate receives &i32.
        .filter(|number| number % 2 == 0)
        // map transforms each i32 using the closure and factor captured from the environment.
        .map(|number| number * factor)
        // collect consumes the iterator: filter and map now run and build the Vec.
        .collect();

    // assert_eq! compares its two arguments and panics if they differ. Here it documents and checks the expected result when main runs.
    assert_eq!(result, vec![6, 12]);

    // println! is a macro: ! distinguishes its call from a function. It prints a line; {} formats values, {name} captures a binding, and {:?} uses Debug.
    println!("{result:?}");
}
```

## Practice

Filter numbers above a threshold captured by a closure.

Explain in your own words what changed and which compiler message helped you. You do not need to get it right on the first try.

[← Index](../../README.en.md) · [Next →](../leccion14_modules/_modules.en.md)
