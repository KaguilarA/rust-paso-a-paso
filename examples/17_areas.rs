// ES: Ejercicio de áreas — docs/es/17_areas.md
// EN: Area exercise — docs/en/17_areas.md

// ES: use importa π de la biblioteca estándar; evitamos inventar una aproximación como 3.14.
// EN: use imports π from the standard library; avoid a homemade approximation such as 3.14.
use std::f64::consts::PI;

// ES: Contrato: dimensiones finitas, no negativas y suficientemente pequeñas para que el área quepa en f64.
// EN: Contract: finite, nonnegative dimensions small enough for their area to fit in f64.
// ES: Este primer ejercicio no valida entradas; la guía propone añadir Result como ampliación.
// EN: This first exercise does not validate inputs; the guide suggests adding Result as an extension.

// ES: fn declara la función; side: f64 recibe un decimal de 64 bits; -> f64 indica el retorno.
// EN: fn declares the function; side: f64 accepts a 64-bit float; -> f64 declares the return.
fn square_area(side: f64) -> f64 {
    // ES: Área del cuadrado = lado × lado. Sin ; devolvemos esta expresión.
    // EN: Square area = side × side. Without ; we return this expression.
    side * side
}

// ES: Dos parámetros separados por coma: base y altura perpendicular, no el lado inclinado.
// EN: Two comma-separated parameters: base and perpendicular height, not the sloping side.
fn triangle_area(base: f64, height: f64) -> f64 {
    // ES: Área del triángulo = base × altura / 2; 2.0 es un literal decimal compatible con f64.
    // EN: Triangle area = base × height / 2; 2.0 is a floating-point literal compatible with f64.
    base * height / 2.0
}

// ES: Recibimos el radio (del centro al borde), no el diámetro (de borde a borde).
// EN: Accept the radius (center to edge), not the diameter (edge to edge).
fn circle_area(radius: f64) -> f64 {
    // ES: Área del círculo = π × radio². En Rust ^ no eleva al cuadrado; aquí multiplicamos.
    // EN: Circle area = π × radius². Rust’s ^ does not square a value; multiply here instead.
    PI * radius * radius
}

// ES: El rectángulo usa dos dimensiones: ancho y altura, expresadas en la misma unidad.
// EN: A rectangle uses two dimensions: width and height, expressed in the same unit.
fn rectangle_area(width: f64, height: f64) -> f64 {
    // ES: Área del rectángulo = ancho × altura; no confundirla con el perímetro.
    // EN: Rectangle area = width × height; do not confuse this with perimeter.
    width * height
}

// ES: main inicia el ejemplo; cambia estos valores para experimentar, usando metros en todos.
// EN: main starts the example; change these values to experiment, using meters throughout.
fn main() {
    // ES: let crea enlaces inmutables; sus nombres explican el papel de cada medida.
    // EN: let creates immutable bindings; their names explain the role of each measurement.
    let side = 4.0;
    let base = 6.0;
    let triangle_height = 3.0;
    let radius = 2.0;
    let width = 5.0;
    let rectangle_height = 3.0;

    // ES: Las llamadas calculan con precisión f64; {:.2} solo muestra dos decimales, no cambia el valor.
    // EN: Calls calculate with f64 precision; {:.2} only displays two decimals, without changing the value.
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

// ES: Este módulo solo se compila con cargo test, no al ejecutar main normalmente.
// EN: This module is only compiled with cargo test, not when normally running main.
#[cfg(test)]
mod tests {
    // ES: super importa las funciones del módulo padre para comprobar sus resultados.
    // EN: super imports functions from the parent module so we can check their results.
    use super::{circle_area, rectangle_area, square_area, triangle_area};

    // ES: Los decimales pueden redondearse en binario; comprobamos una tolerancia para estos valores pequeños.
    // EN: Floating-point values may round in binary; check a tolerance for these small values.
    fn assert_close(actual: f64, expected: f64) {
        // ES: abs obtiene la diferencia absoluta; 1e-10 significa 0.0000000001.
        // EN: abs gives the absolute difference; 1e-10 means 0.0000000001.
        assert!(
            (actual - expected).abs() < 1e-10,
            "expected {expected}, got {actual}"
        );
    }

    // ES: #[test] registra cada caso; se pueden ejecutar todos con cargo test --example 17_areas.
    // EN: #[test] registers each case; run them all with cargo test --example 17_areas.
    #[test]
    fn square_with_side_four() {
        // ES: 4 × 4 = 16 unidades cuadradas.
        // EN: 4 × 4 = 16 square units.
        assert_close(square_area(4.0), 16.0);
    }

    // ES: Verifica que la fórmula del triángulo divide entre dos.
    // EN: Check that the triangle formula divides by two.
    #[test]
    fn triangle_with_base_six_and_height_three() {
        assert_close(triangle_area(6.0, 3.0), 9.0);
    }

    // ES: Un radio de 2 produce aproximadamente 12.566370614359172, antes del formato de pantalla.
    // EN: A radius of 2 yields approximately 12.566370614359172 before display formatting.
    #[test]
    fn circle_with_radius_two() {
        assert_close(circle_area(2.0), 12.566_370_614_359_172);
    }

    // ES: Usamos lados diferentes para distinguir rectángulo y cuadrado.
    // EN: Use different side lengths to distinguish a rectangle from a square.
    #[test]
    fn rectangle_with_width_five_and_height_three() {
        assert_close(rectangle_area(5.0, 3.0), 15.0);
    }

    // ES: Una dimensión nula permite representar un caso degenerado de área cero.
    // EN: A zero dimension allows a degenerate case with zero area.
    #[test]
    fn zero_dimensions_give_zero_area() {
        assert_close(square_area(0.0), 0.0);
        assert_close(triangle_area(0.0, 3.0), 0.0);
        assert_close(triangle_area(6.0, 0.0), 0.0);
        assert_close(circle_area(0.0), 0.0);
        assert_close(rectangle_area(0.0, 3.0), 0.0);
        assert_close(rectangle_area(5.0, 0.0), 0.0);
    }

    // ES: Las dimensiones también pueden tener fracciones; no usamos división entera.
    // EN: Dimensions may be fractional; we do not use integer division.
    #[test]
    fn fractional_dimensions_are_supported() {
        assert_close(square_area(1.5), 2.25);
        assert_close(triangle_area(2.5, 1.5), 1.875);
        assert_close(circle_area(0.5), 0.785_398_163_397_448_3);
        assert_close(rectangle_area(2.5, 1.5), 3.75);
    }
}
