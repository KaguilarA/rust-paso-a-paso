# 17. Exercise: shape areas

[Español](../es/17_areas.md) · [English](../en/17_areas.md)

## What we will build

A program that calculates the area of a square, triangle, circle, and rectangle. Area describes how much space a surface covers; perimeter measures its boundary. If lengths are in meters, area is in square meters (m²).

We will apply variables, functions, parameters, return values, arithmetic, imports, output formatting, and tests. You can start after lesson 03; return to lesson 16 to understand tests. For your first program, read [Rust from zero](00_start_here.md).

## Formulas and predictions

| Shape | Required inputs | Formula | Example inputs | Expected area |
| --- | --- | --- | --- | --- |
| Square | Side | side × side | 4 m | 16 m² |
| Triangle | Base and perpendicular height | base × height / 2 | 6 m and 3 m | 9 m² |
| Circle | Radius | π × radius × radius | 2 m | ≈ 12.566370614359172 m² |
| Rectangle | Width and height | width × height | 5 m and 3 m | 15 m² |

A triangle’s height is perpendicular to its base; it is not necessarily one of its sides. Radius is half the diameter. π is a mathematical constant: import it from `std::f64::consts::PI` instead of writing 3.14.

## Step by step

1. Write the four formulas on paper and predict results using the table.
2. Open [17_areas.rs](../../examples/17_areas.rs). Identify each name after `fn`, parameter types after `:`, and return type after `->`.
3. Notice that each function returns its final expression without `;`. It neither prints nor reads input: it receives dimensions and returns an area.
4. Find `main`. Its variables hold measurements in meters; each call passes values to a function.
5. Run the example from the repository root and compare the output.
6. Change the square’s side to `1.5`, predict `2.25`, and run it again.
7. Run the tests: they cover all four shapes, zero dimensions, and fractional dimensions.

```sh
cargo run --example 17_areas
cargo test --example 17_areas
```

## Expected output

```text
Cuadrado / Square: 16.00 m²
Triángulo / Triangle: 9.00 m²
Círculo / Circle: 12.57 m²
Rectángulo / Rectangle: 15.00 m²
```

## Syntax and precision

- `fn square_area(side: f64) -> f64`: a function accepts a 64-bit floating-point number and returns another. `f64` supports fractions, but many decimal quantities are approximate in binary.
- `base * height / 2.0`: `*` multiplies, `/` divides, and `2.0` is floating-point. Integer division would discard the fractional part.
- `PI * radius * radius`: squares by multiplying. `^` is XOR for types that support it, not exponentiation; it cannot square an `f64`.
- `println!("... {:.2}", area)`: displays two decimals without rounding the stored value. The circle is calculated with `f64` precision and displayed as `12.57`.
- `(actual - expected).abs() < 1e-10`: compares absolute error against a tolerance of 0.0000000001, suitable for the small values in these tests. One universal tolerance does not suit every magnitude.

## Exercise assumptions

Dimensions must be finite, nonnegative, and small enough for calculations to fit in `f64`. Zero represents a degenerate case with zero area. These initial functions **do not validate** negatives, NaN, infinity, or overflow. `f64` also does not express units: mixing centimeters and meters would be a model error even if the code compiles. Output is a calculation from given dimensions, not a sensor measurement or an interactive menu.

## Commented code

```rust
// use imports π from the standard library; avoid a homemade approximation such as 3.14.
use std::f64::consts::PI;

// Contract: finite, nonnegative dimensions small enough for their area to fit in f64.
// This first exercise does not validate inputs; the guide suggests adding Result as an extension.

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

// main starts the example; change these values to experiment, using meters throughout.
fn main() {
    // let creates immutable bindings; their names explain the role of each measurement.
    let side = 4.0;
    let base = 6.0;
    let triangle_height = 3.0;
    let radius = 2.0;
    let width = 5.0;
    let rectangle_height = 3.0;

    // Calls calculate with f64 precision; {:.2} only displays two decimals, without changing the value.
    println!("Cuadrado / Square: {:.2} m²", square_area(side));
    println!(
        "Triángulo / Triangle: {:.2} m²",
        triangle_area(base, triangle_height)
    );
    println!("Círculo / Circle: {:.2} m²", circle_area(radius));
    println!(
        "Rectángulo / Rectangle: {:.2} m²",
        rectangle_area(width, rectangle_height)
    );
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

    // #[test] registers each case; run them all with cargo test --example 17_areas.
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
}
```

## Further challenges

1. Before changing code, predict all four areas if you double every dimension. Check that each area quadruples.
2. Add tests for a circle of radius `1.0` and a rectangle of `2.5` by `4.0`.
3. Write a function that accepts a diameter and calls `circle_area` with half of it.
4. After lesson 10, return `Result<f64, ...>` and reject negative or nonfinite dimensions and nonfinite results. Add tests for them.
5. After studying structs, enums, and methods, model all four shapes with an `enum Shape` and an `area(&self)` method using `match`.
6. As an extension, read dimensions from the terminal and handle errors when parsing numbers.

[← Tests](16_testing.md) · [Index](../../README.en.md)
