# 17. Exercise: shape areas

[Español](_areas.md) · [English](_areas.en.md)

[Lesson execution guide](../../RUNNING.en.md)

## Exactly what this file teaches

This file is a Rust lesson: each example operation maps to an observable learning objective.

| Syntax or block | What you should be able to explain or demonstrate |
| --- | --- |
| `square_area; triangle_area; circle_area; rectangle_area` | Relate the four formulas to parameters and m² units. |
| `run; match; 1–4` | Choose a shape in the terminal and request only its dimensions. |
| `read_line; flush; BufRead; Write` | Explain input, output, and testable streams. |
| `parse_positive; Result; loop` | Reject text, zero, negatives, and nonfinite values; retry until valid. |
| `is_finite; Cursor; #[test]` | Check numeric limits, end of input, and all four complete routes. |

For teaching: ask the learner to read code in order, predict its result, and explain the exercise without copying comments. Source code and this guide form one lesson.

## What we will build

An interactive menu program that calculates the area of a square, triangle, circle, and rectangle. Area describes how much space a surface covers; perimeter measures its boundary. If lengths are in meters, area is in square meters (m²).

We will apply functions, loops, `match`, `Result`, terminal input, validation, output formatting, and tests. Review lessons 03, 04, 09, 10, and 16 to understand each part. For your first program, read [Rust from zero](../../docs/en/00_start_here.md).

## Formulas and predictions

| Shape | Required inputs | Formula | Example inputs | Expected area |
| --- | --- | --- | --- | --- |
| Square | Side | side × side | 4 m | 16 m² |
| Triangle | Base and perpendicular height | base × height / 2 | 6 m and 3 m | 9 m² |
| Circle | Radius | π × radius × radius | 2 m | ≈ 12.566370614359172 m² |
| Rectangle | Width and height | width × height | 5 m and 3 m | 15 m² |

A triangle’s height is perpendicular to its base; it is not necessarily one of its sides. Radius is half the diameter. π is a mathematical constant: import it from `std::f64::consts::PI` instead of writing 3.14.

## Step by step

1. Run `cargo run --example leccion17_areas` from the repository root.
2. Select **1: square**, **2: triangle**, **3: circle**, or **4: rectangle**, then press Enter. Any other choice is requested again.
3. Enter each requested dimension in meters and press Enter. Use a dot for decimals: `2.5`.
4. Text, empty input, zero, negatives, NaN, or infinity produce an explanatory message and repeat the same prompt.
5. After all dimensions are entered, only the selected shape’s area is displayed and the program ends. Run it again to choose another shape.
6. Open [_areas.rs](_areas.rs): follow `main` → `run` → `read_positive` → `parse_positive`, followed by the math function.
7. Run the tests: they cover formulas, validation, all four choices, retries, end of input, and out-of-range areas.

```sh
cargo run --example leccion17_areas
cargo test --example leccion17_areas
```

## Example session

Values after each prompt are typed by the user:

```text
Áreas / Areas (medidas en metros / measurements in meters)
1. Cuadrado / Square
2. Triángulo / Triangle
3. Círculo / Circle
4. Rectángulo / Rectangle
Opción / Choice (1-4): 1
Lado / Side (m): hello
Ingresa un número / Enter a number (ejemplo / example: 2.5).
Lado / Side (m): -4
La medida debe ser positiva y finita / Measurement must be positive and finite.
Lado / Side (m): 4
Cuadrado / Square: 16.00 m²
```

## How input works

- `stdin` receives text; `stdout` displays prompts and results. `read_line` reads a line into a mutable `String`.
- `write!` writes a prompt without a newline; `flush()` makes it visible before waiting for an answer.
- `trim()` removes surrounding whitespace and the newline. `parse::<f64>()` attempts conversion and returns `Result`, because not every string is a number.
- `is_finite()` excludes NaN and infinities; `value > 0.0` requires a strictly positive dimension. Neither `0` nor `-0` satisfies this rule.
- `match` distinguishes `Ok` from `Err`. `loop` repeats the prompt after validation fails; `?` propagates read or write errors.
- Parameters `&mut impl BufRead` and `&mut impl Write` accept either the real terminal or simulated streams for tests. They are mutable borrows of objects implementing those traits, not copies of the terminal.
- End of input returns an error and terminates; it is not treated as an invalid number to request forever.

## Syntax and precision

- `fn square_area(side: f64) -> f64`: a function accepts a 64-bit floating-point number and returns another. `f64` supports fractions, but many decimal quantities are approximate in binary.
- `base * height / 2.0`: `*` multiplies, `/` divides, and `2.0` is floating-point. Integer division would discard the fractional part.
- `PI * radius * radius`: squares by multiplying. `^` is XOR for types that support it, not exponentiation; it cannot square an `f64`.
- `println!("... {:.2}", area)`: displays two decimals without rounding the stored value. The circle is calculated with `f64` precision and displayed as `12.57`.
- `(actual - expected).abs() < 1e-10`: compares absolute error against a tolerance of 0.0000000001, suitable for the small values in these tests. One universal tolerance does not suit every magnitude.

## Limits and units

The terminal accepts only finite, strictly positive dimensions. Multiplying valid inputs can still produce infinity or round down to zero due to `f64` limits: the program detects these results and requests the shape’s dimensions again. Scientific notation such as `1e2` is accepted if it passes validation; decimal commas and unit suffixes such as `2m` are rejected.

Formula functions receive numbers already validated by the menu. Their mathematical tests include zero to check formula boundaries; that does not mean the menu accepts zero. `f64` does not represent units, so use meters for every dimension. A very small positive area may display as `0.00` with two-decimal formatting: its calculated value is unchanged.

## Commented code

```rust
// use imports π from the standard library; avoid a homemade approximation such as 3.14.
use std::f64::consts::PI;
// BufRead reads lines; Write prints and flushes the output buffer.
use std::io::{self, BufRead, Write};

// Math functions receive dimensions already validated by the menu.

// fn declares the function; side: f64 accepts a 64-bit float; -> f64 declares the return.
fn square_area(side: f64) -> f64 {
    // Square area = side × side. Without ; we return this expression.
    side * side
}

// Two comma-separated parameters: base and perpendicular height, not the sloping side.
fn triangle_area(base: f64, height: f64) -> f64 {
    // Triangle area = base × height / 2; 2.0 is a floating-point literal compatible with f64.
    base * height / 2.0
}

// Accept the radius (center to edge), not the diameter (edge to edge).
fn circle_area(radius: f64) -> f64 {
    // Circle area = π × radius². Rust’s ^ does not square a value; multiply here instead.
    PI * radius * radius
}

// A rectangle uses two dimensions: width and height, expressed in the same unit.
fn rectangle_area(width: f64, height: f64) -> f64 {
    // Rectangle area = width × height; do not confuse this with perimeter.
    width * height
}

// Convert text to f64, then check the exercise rules.
fn parse_positive(input: &str) -> Result<f64, &'static str> {
    // trim removes whitespace; parse can fail; map_err translates the error; ? propagates it.
    let value = input
        .trim()
        .parse::<f64>()
        .map_err(|_| "Ingresa un número / Enter a number (ejemplo / example: 2.5).")?;
    // NaN and infinity can parse as f64, but are invalid measurements; zero is not positive.
    if !value.is_finite() || value <= 0.0 {
        return Err(
            "La medida debe ser positiva y finita / Measurement must be positive and finite.",
        );
    }
    Ok(value)
}

// Generics allow using the actual terminal or simulated input in tests.
fn read_line(
    input: &mut impl BufRead,
    output: &mut impl Write,
    prompt: &str,
) -> io::Result<String> {
    // write! adds no newline; flush shows the prompt before waiting for an answer.
    write!(output, "{prompt}")?;
    output.flush()?;
    let mut line = String::new();
    // Zero bytes means end of input; exiting avoids looping forever when stdin closes.
    if input.read_line(&mut line)? == 0 {
        return Err(io::Error::new(
            io::ErrorKind::UnexpectedEof,
            "Entrada cerrada / Input closed",
        ));
    }
    Ok(line)
}

// Repeat the prompt until a positive number is entered; actual read errors propagate.
fn read_positive(
    input: &mut impl BufRead,
    output: &mut impl Write,
    prompt: &str,
) -> io::Result<f64> {
    loop {
        let line = read_line(input, output, prompt)?;
        match parse_positive(&line) {
            Ok(value) => return Ok(value),
            Err(message) => writeln!(output, "{message}")?,
        }
    }
}

// io::Result expresses input/output failures; invalid menu choices are requested again.
fn run(input: &mut impl BufRead, output: &mut impl Write) -> io::Result<()> {
    writeln!(
        output,
        "Áreas / Areas (medidas en metros / measurements in meters)"
    )?;
    writeln!(
        output,
        "1. Cuadrado / Square\n2. Triángulo / Triangle\n3. Círculo / Circle\n4. Rectángulo / Rectangle"
    )?;
    // Only these four strings are valid choices; trim allows surrounding whitespace.
    let choice = loop {
        let line = read_line(input, output, "Opción / Choice (1-4): ")?;
        match line.trim() {
            "1" | "2" | "3" | "4" => break line.trim().to_owned(),
            _ => writeln!(output, "Opción inválida / Invalid choice: 1, 2, 3, 4.")?,
        }
    };

    // A match selects which dimensions to request and which formula to use; calculate only the chosen shape.
    loop {
        let (name, area) = match choice.as_str() {
            "1" => {
                let side = read_positive(input, output, "Lado / Side (m): ")?;
                ("Cuadrado / Square", square_area(side))
            }
            "2" => {
                let base = read_positive(input, output, "Base (m): ")?;
                let height = read_positive(
                    input,
                    output,
                    "Altura perpendicular / Perpendicular height (m): ",
                )?;
                ("Triángulo / Triangle", triangle_area(base, height))
            }
            "3" => {
                let radius = read_positive(input, output, "Radio / Radius (m): ")?;
                ("Círculo / Circle", circle_area(radius))
            }
            "4" => {
                let width = read_positive(input, output, "Ancho / Width (m): ")?;
                let height = read_positive(input, output, "Altura / Height (m): ")?;
                ("Rectángulo / Rectangle", rectangle_area(width, height))
            }
            // Earlier validation guarantees we never reach this arm.
            _ => unreachable!("validated menu choice"),
        };
        // Even with finite inputs, multiplication can overflow or round down to zero.
        if !area.is_finite() || area <= 0.0 {
            writeln!(
                output,
                "Área fuera de rango; ingresa otras medidas / Area out of range; enter other dimensions."
            )?;
            continue;
        }
        // {:.2} displays two decimals without changing the calculated value; then the program ends.
        writeln!(output, "{name}: {area:.2} m²")?;
        return Ok(());
    }
}

// main connects the reusable flow to stdin/stdout; lock keeps access to both throughout the session.
fn main() -> io::Result<()> {
    run(&mut io::stdin().lock(), &mut io::stdout().lock())
}

// This module is only compiled with cargo test, not when normally running main.
#[cfg(test)]
mod tests {
    // super imports functions from the parent module so we can check their results.
    use super::{circle_area, rectangle_area, square_area, triangle_area};

    // Floating-point values may round in binary; check a tolerance for these small values.
    fn assert_close(actual: f64, expected: f64) {
        // abs gives the absolute difference; 1e-10 means 0.0000000001.
        assert!(
            (actual - expected).abs() < 1e-10,
            "expected {expected}, got {actual}"
        );
    }

    // #[test] registers each case; run them all with cargo test --example leccion17_areas.
    #[test]
    fn square_with_side_four() {
        // 4 × 4 = 16 square units.
        assert_close(square_area(4.0), 16.0);
    }

    // Check that the triangle formula divides by two.
    #[test]
    fn triangle_with_base_six_and_height_three() {
        assert_close(triangle_area(6.0, 3.0), 9.0);
    }

    // A radius of 2 yields approximately 12.566370614359172 before display formatting.
    #[test]
    fn circle_with_radius_two() {
        assert_close(circle_area(2.0), 12.566_370_614_359_172);
    }

    // Use different side lengths to distinguish a rectangle from a square.
    #[test]
    fn rectangle_with_width_five_and_height_three() {
        assert_close(rectangle_area(5.0, 3.0), 15.0);
    }

    // A zero dimension allows a degenerate case with zero area.
    #[test]
    fn zero_dimensions_give_zero_area() {
        assert_close(square_area(0.0), 0.0);
        assert_close(triangle_area(0.0, 3.0), 0.0);
        assert_close(triangle_area(6.0, 0.0), 0.0);
        assert_close(circle_area(0.0), 0.0);
        assert_close(rectangle_area(0.0, 3.0), 0.0);
        assert_close(rectangle_area(5.0, 0.0), 0.0);
    }

    // Dimensions may be fractional; we do not use integer division.
    #[test]
    fn fractional_dimensions_are_supported() {
        assert_close(square_area(1.5), 2.25);
        assert_close(triangle_area(2.5, 1.5), 1.875);
        assert_close(circle_area(0.5), 0.785_398_163_397_448_3);
        assert_close(rectangle_area(2.5, 1.5), 3.75);
    }

    // Check validation using classes of invalid input, not just a happy-path example.
    #[test]
    fn rejects_invalid_measurements() {
        for input in [
            "", " ", "hello", "2m", "2,5", "0", "-0", "-2.5", "NaN", "inf", "-inf", "1e999",
        ] {
            assert!(super::parse_positive(input).is_err(), "accepted {input:?}");
        }
        assert_close(super::parse_positive(" 2.5 ").unwrap(), 2.5);
    }

    // Cursor simulates stdin and Vec captures stdout; test all four complete menu routes.
    #[test]
    fn menu_calculates_each_shape() {
        for (input, expected) in [
            ("1\n4\n", "Cuadrado / Square: 16.00 m²"),
            ("2\n6\n3\n", "Triángulo / Triangle: 9.00 m²"),
            ("3\n2\n", "Círculo / Circle: 12.57 m²"),
            ("4\n5\n3\n", "Rectángulo / Rectangle: 15.00 m²"),
        ] {
            let mut output = Vec::new();
            super::run(&mut std::io::Cursor::new(input), &mut output).unwrap();
            assert!(String::from_utf8(output).unwrap().contains(expected));
        }
    }

    // An invalid answer neither terminates the program nor consumes the next valid measurement.
    #[test]
    fn menu_retries_invalid_choices_and_measurements() {
        let input = "hello\n0\n5\n1.0\n1\nno\n0\n-2\nNaN\ninf\n2.5\n";
        let mut output = Vec::new();
        super::run(&mut std::io::Cursor::new(input), &mut output).unwrap();
        let output = String::from_utf8(output).unwrap();
        assert_eq!(output.matches("Invalid choice").count(), 4);
        assert_eq!(output.matches("Enter a number").count(), 1);
        assert_eq!(output.matches("positive and finite").count(), 4);
        assert!(output.contains("Cuadrado / Square: 6.25 m²"));
    }

    // If stdin closes at the menu or during measurements, return an error without an infinite loop.
    #[test]
    fn closed_input_returns_an_error() {
        for input in ["", "1\n", "2\n6\n"] {
            let error = super::run(&mut std::io::Cursor::new(input), &mut Vec::new()).unwrap_err();
            assert_eq!(error.kind(), std::io::ErrorKind::UnexpectedEof);
        }
    }

    // Do not display infinity or zero caused by range limits; request dimensions again.
    #[test]
    fn retries_unrepresentable_area() {
        for input in ["1\n1e308\n4\n", "1\n1e-300\n4\n"] {
            let mut output = Vec::new();
            super::run(&mut std::io::Cursor::new(input), &mut output).unwrap();
            let output = String::from_utf8(output).unwrap();
            assert!(output.contains("Area out of range"));
            assert!(output.contains("Cuadrado / Square: 16.00 m²"));
        }
    }
}
```

## Further challenges

1. Run all four choices and confirm the table’s results. Double every dimension and check that the area quadruples.
2. Enter `hello`, an empty line, `0`, `-2`, `NaN`, and `inf`, and explain which validation step rejects each.
3. Add a choice for calculating from a circle’s diameter, halving it before calling `circle_area`.
4. Model the shapes using `enum Shape` and an `area(&self)` method.
5. Add a prompt to repeat calculations without restarting the program, along with tests.

[← Tests](../leccion16_testing/_testing.en.md) · [Index](../../README.en.md)
