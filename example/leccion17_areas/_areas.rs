// ES: Ejercicio de áreas — example/leccion17_areas/_areas.md
// EN: Area exercise — example/leccion17_areas/_areas.en.md

// ES: use importa π de la biblioteca estándar; evitamos inventar una aproximación como 3.14.
// EN: use imports π from the standard library; avoid a homemade approximation such as 3.14.
use std::f64::consts::PI;
// ES: BufRead permite leer líneas; Write permite imprimir y vaciar el búfer de salida.
// EN: BufRead reads lines; Write prints and flushes the output buffer.
use std::io::{self, BufRead, Write};

// ES: Las funciones matemáticas reciben medidas previamente validadas por el menú.
// EN: Math functions receive dimensions already validated by the menu.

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

// ES: Convertimos texto a f64 y luego verificamos las reglas del ejercicio.
// EN: Convert text to f64, then check the exercise rules.
fn parse_positive(input: &str) -> Result<f64, &'static str> {
    // ES: trim quita espacios; parse puede fallar; map_err traduce el error; ? lo propaga.
    // EN: trim removes whitespace; parse can fail; map_err translates the error; ? propagates it.
    let value = input
        .trim()
        .parse::<f64>()
        .map_err(|_| "Ingresa un número / Enter a number (ejemplo / example: 2.5).")?;
    // ES: NaN e infinito pueden convertirse a f64, pero no son medidas válidas; cero no es positivo.
    // EN: NaN and infinity can parse as f64, but are invalid measurements; zero is not positive.
    if !value.is_finite() || value <= 0.0 {
        return Err(
            "La medida debe ser positiva y finita / Measurement must be positive and finite.",
        );
    }
    Ok(value)
}

// ES: Los genéricos permiten usar la terminal real o entradas simuladas en las pruebas.
// EN: Generics allow using the actual terminal or simulated input in tests.
fn read_line(
    input: &mut impl BufRead,
    output: &mut impl Write,
    prompt: &str,
) -> io::Result<String> {
    // ES: write! no agrega salto de línea; flush muestra el mensaje antes de esperar una respuesta.
    // EN: write! adds no newline; flush shows the prompt before waiting for an answer.
    write!(output, "{prompt}")?;
    output.flush()?;
    let mut line = String::new();
    // ES: Cero bytes indica fin de entrada; salir evita repetir para siempre cuando se cierra stdin.
    // EN: Zero bytes means end of input; exiting avoids looping forever when stdin closes.
    if input.read_line(&mut line)? == 0 {
        return Err(io::Error::new(
            io::ErrorKind::UnexpectedEof,
            "Entrada cerrada / Input closed",
        ));
    }
    Ok(line)
}

// ES: Repetimos la pregunta hasta recibir un número positivo; un error de lectura sí se propaga.
// EN: Repeat the prompt until a positive number is entered; actual read errors propagate.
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

// ES: io::Result expresa posibles errores de entrada/salida; las opciones inválidas se vuelven a pedir.
// EN: io::Result expresses input/output failures; invalid menu choices are requested again.
fn run(input: &mut impl BufRead, output: &mut impl Write) -> io::Result<()> {
    writeln!(
        output,
        "Áreas / Areas (medidas en metros / measurements in meters)"
    )?;
    writeln!(
        output,
        "1. Cuadrado / Square\n2. Triángulo / Triangle\n3. Círculo / Circle\n4. Rectángulo / Rectangle"
    )?;
    // ES: Solo estas cuatro cadenas son opciones válidas; trim permite espacios alrededor.
    // EN: Only these four strings are valid choices; trim allows surrounding whitespace.
    let choice = loop {
        let line = read_line(input, output, "Opción / Choice (1-4): ")?;
        match line.trim() {
            "1" | "2" | "3" | "4" => break line.trim().to_owned(),
            _ => writeln!(output, "Opción inválida / Invalid choice: 1, 2, 3, 4.")?,
        }
    };

    // ES: Un match selecciona qué medidas pedir y qué fórmula aplicar; solo calculamos la figura elegida.
    // EN: A match selects which dimensions to request and which formula to use; calculate only the chosen shape.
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
            // ES: La validación anterior garantiza que nunca lleguemos a esta rama.
            // EN: Earlier validation guarantees we never reach this arm.
            _ => unreachable!("validated menu choice"),
        };
        // ES: Aun con entradas finitas, la multiplicación puede desbordar o redondearse a cero.
        // EN: Even with finite inputs, multiplication can overflow or round down to zero.
        if !area.is_finite() || area <= 0.0 {
            writeln!(
                output,
                "Área fuera de rango; ingresa otras medidas / Area out of range; enter other dimensions."
            )?;
            continue;
        }
        // ES: {:.2} muestra dos decimales sin cambiar el valor calculado; después termina el programa.
        // EN: {:.2} displays two decimals without changing the calculated value; then the program ends.
        writeln!(output, "{name}: {area:.2} m²")?;
        return Ok(());
    }
}

// ES: main conecta el flujo reutilizable con stdin/stdout; lock mantiene acceso a ambos durante la sesión.
// EN: main connects the reusable flow to stdin/stdout; lock keeps access to both throughout the session.
fn main() -> io::Result<()> {
    run(&mut io::stdin().lock(), &mut io::stdout().lock())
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

    // ES: #[test] registra cada caso; se pueden ejecutar todos con cargo test --example leccion17_areas.
    // EN: #[test] registers each case; run them all with cargo test --example leccion17_areas.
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

    // ES: Comprobamos la validación con clases de entradas inválidas, no solo un ejemplo feliz.
    // EN: Check validation using classes of invalid input, not just a happy-path example.
    #[test]
    fn rejects_invalid_measurements() {
        for input in [
            "", " ", "hello", "2m", "2,5", "0", "-0", "-2.5", "NaN", "inf", "-inf", "1e999",
        ] {
            assert!(super::parse_positive(input).is_err(), "accepted {input:?}");
        }
        assert_close(super::parse_positive(" 2.5 ").unwrap(), 2.5);
    }

    // ES: Cursor simula stdin y Vec recoge stdout; probamos las cuatro rutas completas del menú.
    // EN: Cursor simulates stdin and Vec captures stdout; test all four complete menu routes.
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

    // ES: Una respuesta inválida no termina el programa ni consume la siguiente medida válida.
    // EN: An invalid answer neither terminates the program nor consumes the next valid measurement.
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

    // ES: Si stdin se cierra en el menú o durante las medidas, devolvemos error sin bucle infinito.
    // EN: If stdin closes at the menu or during measurements, return an error without an infinite loop.
    #[test]
    fn closed_input_returns_an_error() {
        for input in ["", "1\n", "2\n6\n"] {
            let error = super::run(&mut std::io::Cursor::new(input), &mut Vec::new()).unwrap_err();
            assert_eq!(error.kind(), std::io::ErrorKind::UnexpectedEof);
        }
    }

    // ES: No mostramos infinito ni cero por desbordamiento; volvemos a pedir las medidas.
    // EN: Do not display infinity or zero caused by range limits; request dimensions again.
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
