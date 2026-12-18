# 04. Conditions and loops

[Español](_control_flow.md) · [English](_control_flow.en.md)

[First time using Rust? Read lesson 00](../../docs/en/00_start_here.md). Example comments explain statements and symbols where they appear.

[Lesson execution guide](../../RUNNING.en.md)

## Exactly what this file teaches

This file is a Rust lesson: each example operation maps to an observable learning objective.

| Syntax or block | What you should be able to explain or demonstrate |
| --- | --- |
| `for; 1..=5` | Traverse an inclusive range and accumulate 15. |
| `if ... else` | Use a boolean condition to produce a value. |
| `while; -=` | Explain the exit condition and avoid an infinite loop. |
| `loop; break` | Return 30 from a loop using break with a value. |

For teaching: ask the learner to read code in order, predict its result, and explain the exercise without copying comments. Source code and this guide form one lesson.

## What you will learn

`if` requires a boolean and can return a value. `for` traverses iterables. `while` repeats while a condition holds. `loop` continues until `break`.

## Step by step

1. Open the [example](_control_flow.rs) and read its operations from top to bottom.
2. Before running it, predict the output and explain each assertion.
3. Run the command and compare the result with your prediction.
4. Modify the example using the exercise and run it again.

```sh
cargo run --example leccion4_control_flow
```

```rust
// fn declares a function; main is the entry point; () means no parameters; { opens its body.
fn main() {
    // Mutable accumulator: it stores the running sum during iteration.
    let mut sum = 0;

    // for visits each value in the range; ..= includes the endpoint 5, whereas .. would exclude it.
    for number in 1..=5 {
        // Each iteration adds the current value to the accumulator; the final total is 15.
        sum += number;
    }

    // if is an expression; both branches return &str. > compares and produces a bool.
    let label = if sum > 10 { "large" } else { "small" };
    // This counter must change so the while condition eventually becomes false.
    let mut remaining = 2;

    // while evaluates the bool before each iteration; it stops entering when the count is zero.
    while remaining > 0 {
        // -= subtracts and reassigns; without this progress the loop would not terminate.
        remaining -= 1;
    }

    // Count iterations to demonstrate a loop that terminates through break.
    let mut attempts = 0;

    // loop repeats without its own condition; its value is what we pass to break.
    let answer = loop {
        // Advance one iteration before checking the exit condition.
        attempts += 1;
        // == compares equality; = assigns. This branch runs on the second iteration.
        if attempts == 2 {
            // break exits the loop and supplies 15 * 2 as the value of the loop expression.
            break sum * attempts;
        }
    };

    // assert_eq! compares its two arguments and panics if they differ. Here it documents and checks the expected result when main runs.
    assert_eq!(answer, 30);

    // println! is a macro: ! distinguishes its call from a function. It prints a line; {} formats values, {name} captures a binding, and {:?} uses Debug.
    println!("{sum}: {label}, remaining={remaining}");
}
```

## Practice

Sum only the even numbers from 1 to 10.

Explain in your own words what changed and which compiler message helped you. You do not need to get it right on the first try.

[← Index](../../README.en.md) · [Next →](../leccion5_ownership/_ownership.en.md)
