# 17. Ejercicio: áreas de figuras

[Español](_areas.md) · [English](_areas.en.md)

[Guía para ejecutar las lecciones](../../GUIA_EJECUCION.md)

## Qué enseña exactamente este archivo

Este archivo es una lección de Rust: cada operación del ejemplo corresponde a un objetivo observable.

| Sintaxis o bloque | Lo que debes poder explicar o demostrar |
| --- | --- |
| `square_area; triangle_area; circle_area; rectangle_area` | Relacionar las cuatro fórmulas con sus parámetros y unidades m². |
| `run; match; 1–4` | Elegir una figura en terminal y pedir solo sus dimensiones. |
| `read_line; flush; BufRead; Write` | Explicar lectura, salida y flujos simulables en pruebas. |
| `parse_positive; Result; loop` | Rechazar texto, cero, negativos y no finitos; repetir hasta una entrada válida. |
| `is_finite; Cursor; #[test]` | Comprobar límites numéricos, fin de entrada y las cuatro rutas completas. |

Para enseñar: pide que se lea el código en orden, se prediga su resultado y se explique el ejercicio sin copiar los comentarios. El código fuente y esta guía forman una sola lección.

## Qué vamos a construir

Un programa con menú interactivo que calcula el área de un cuadrado, un triángulo, un círculo y un rectángulo. El área indica cuánto espacio ocupa una superficie; el perímetro mide su contorno. Si las longitudes están en metros, el área estará en metros cuadrados (m²).

Aplicaremos funciones, bucles, `match`, `Result`, lectura de terminal, validación, formato de salida y pruebas. Revisa las lecciones 03, 04, 09, 10 y 16 para comprender cada parte. Si es tu primer programa, lee [Rust desde cero](../../docs/es/00_start_here.md).

## Fórmulas y predicciones

| Figura | Datos necesarios | Fórmula | Datos del ejemplo | Área esperada |
| --- | --- | --- | --- | --- |
| Cuadrado | Lado | lado × lado | 4 m | 16 m² |
| Triángulo | Base y altura perpendicular | base × altura / 2 | 6 m y 3 m | 9 m² |
| Círculo | Radio | π × radio × radio | 2 m | ≈ 12.566370614359172 m² |
| Rectángulo | Ancho y altura | ancho × altura | 5 m y 3 m | 15 m² |

La altura del triángulo es perpendicular a la base; no es necesariamente uno de los lados. El radio es la mitad del diámetro. π es una constante matemática: la importamos de `std::f64::consts::PI`, en vez de escribir 3.14.

## Paso a paso

1. Ejecuta `cargo run --example leccion17_areas` desde la raíz del repositorio.
2. Selecciona **1: cuadrado**, **2: triángulo**, **3: círculo** o **4: rectángulo** y presiona Enter. Cualquier otra opción vuelve a solicitarse.
3. Escribe cada medida solicitada, en metros, y presiona Enter. Usa punto para los decimales: `2.5`.
4. Si escribes texto, una entrada vacía, cero, negativos, NaN o infinito, el programa explica el error y repite la misma pregunta.
5. Al completar las medidas, verás solo el área de la figura elegida y el programa terminará. Ejecútalo otra vez para elegir otra figura.
6. Abre [_areas.rs](_areas.rs): sigue el recorrido `main` → `run` → `read_positive` → `parse_positive` y después la función matemática.
7. Ejecuta las pruebas: cubren fórmulas, validación, las cuatro opciones, reintentos, fin de entrada y áreas fuera de rango.

```sh
cargo run --example leccion17_areas
cargo test --example leccion17_areas
```

## Sesión de ejemplo

Los valores después de cada pregunta son lo que escribe el usuario:

```text
Áreas / Areas (medidas en metros / measurements in meters)
1. Cuadrado / Square
2. Triángulo / Triangle
3. Círculo / Circle
4. Rectángulo / Rectangle
Opción / Choice (1-4): 1
Lado / Side (m): hola
Ingresa un número / Enter a number (ejemplo / example: 2.5).
Lado / Side (m): -4
La medida debe ser positiva y finita / Measurement must be positive and finite.
Lado / Side (m): 4
Cuadrado / Square: 16.00 m²
```

## Cómo funciona la entrada

- `stdin` recibe texto; `stdout` muestra preguntas y resultados. `read_line` lee una línea en un `String` mutable.
- `write!` escribe una pregunta sin salto de línea; `flush()` asegura que se vea antes de esperar la respuesta.
- `trim()` quita espacios y el salto de línea. `parse::<f64>()` intenta convertir el texto; devuelve `Result`, porque no todo texto es un número.
- `is_finite()` descarta NaN e infinitos; `value > 0.0` exige una medida estrictamente positiva. Escribir `0` o `-0` no cumple la regla.
- `match` distingue `Ok` y `Err`. `loop` repite la pregunta cuando la validación falla; `?` propaga errores de lectura o escritura.
- Los parámetros `&mut impl BufRead` y `&mut impl Write` aceptan la terminal real o flujos simulados para pruebas. No son copias de la terminal: son préstamos mutables de objetos que cumplen esos traits.
- El fin de entrada devuelve un error y termina; no se interpreta como un número inválido que debamos pedir eternamente.

## Sintaxis y precisión

- `fn square_area(side: f64) -> f64`: una función recibe un número de punto flotante de 64 bits y devuelve otro. `f64` permite fracciones, pero muchas cantidades decimales son aproximadas en binario.
- `base * height / 2.0`: `*` multiplica, `/` divide y `2.0` es decimal. Con enteros, la división descartaría la parte fraccionaria.
- `PI * radius * radius`: calcula el cuadrado multiplicando. `^` es XOR para tipos que lo admiten, no exponenciación; no sirve para elevar un `f64`.
- `println!("... {:.2}", area)`: muestra dos decimales; no redondea el valor almacenado. El círculo se calcula con precisión `f64` y se presenta como `12.57`.
- `(actual - expected).abs() < 1e-10`: compara el error absoluto con una tolerancia de 0.0000000001, adecuada para los valores pequeños de estas pruebas. Una tolerancia universal no sirve para todas las magnitudes.

## Límites y unidades

La terminal solo acepta medidas finitas y estrictamente positivas. Una multiplicación de entradas válidas todavía puede dar infinito o redondearse a cero por los límites de `f64`: el programa detecta esos resultados y vuelve a pedir las medidas de la figura. La notación científica, como `1e2`, se admite si satisface la validación; la coma decimal y textos con unidades, como `2m`, se rechazan.

Las funciones de las fórmulas reciben números ya validados por el menú. Sus pruebas matemáticas incluyen cero para verificar el límite de las fórmulas; eso no significa que el menú acepte cero. `f64` no representa unidades, así que debes usar metros para todas las medidas. Un área positiva muy pequeña podría mostrarse como `0.00` al formatearse con dos decimales: el valor calculado no cambia.

## Código comentado

```rust
// use importa π de la biblioteca estándar; evitamos inventar una aproximación como 3.14.
use std::f64::consts::PI;
// BufRead permite leer líneas; Write permite imprimir y vaciar el búfer de salida.
use std::io::{self, BufRead, Write};

// Las funciones matemáticas reciben medidas previamente validadas por el menú.

// fn declara la función; side: f64 recibe un decimal de 64 bits; -> f64 indica el retorno.
fn square_area(side: f64) -> f64 {
    // Área del cuadrado = lado × lado. Sin ; devolvemos esta expresión.
    side * side
}

// Dos parámetros separados por coma: base y altura perpendicular, no el lado inclinado.
fn triangle_area(base: f64, height: f64) -> f64 {
    // Área del triángulo = base × altura / 2; 2.0 es un literal decimal compatible con f64.
    base * height / 2.0
}

// Recibimos el radio (del centro al borde), no el diámetro (de borde a borde).
fn circle_area(radius: f64) -> f64 {
    // Área del círculo = π × radio². En Rust ^ no eleva al cuadrado; aquí multiplicamos.
    PI * radius * radius
}

// El rectángulo usa dos dimensiones: ancho y altura, expresadas en la misma unidad.
fn rectangle_area(width: f64, height: f64) -> f64 {
    // Área del rectángulo = ancho × altura; no confundirla con el perímetro.
    width * height
}

// Convertimos texto a f64 y luego verificamos las reglas del ejercicio.
fn parse_positive(input: &str) -> Result<f64, &'static str> {
    // trim quita espacios; parse puede fallar; map_err traduce el error; ? lo propaga.
    let value = input
        .trim()
        .parse::<f64>()
        .map_err(|_| "Ingresa un número / Enter a number (ejemplo / example: 2.5).")?;
    // NaN e infinito pueden convertirse a f64, pero no son medidas válidas; cero no es positivo.
    if !value.is_finite() || value <= 0.0 {
        return Err(
            "La medida debe ser positiva y finita / Measurement must be positive and finite.",
        );
    }
    Ok(value)
}

// Los genéricos permiten usar la terminal real o entradas simuladas en las pruebas.
fn read_line(
    input: &mut impl BufRead,
    output: &mut impl Write,
    prompt: &str,
) -> io::Result<String> {
    // write! no agrega salto de línea; flush muestra el mensaje antes de esperar una respuesta.
    write!(output, "{prompt}")?;
    output.flush()?;
    let mut line = String::new();
    // Cero bytes indica fin de entrada; salir evita repetir para siempre cuando se cierra stdin.
    if input.read_line(&mut line)? == 0 {
        return Err(io::Error::new(
            io::ErrorKind::UnexpectedEof,
            "Entrada cerrada / Input closed",
        ));
    }
    Ok(line)
}

// Repetimos la pregunta hasta recibir un número positivo; un error de lectura sí se propaga.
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

// io::Result expresa posibles errores de entrada/salida; las opciones inválidas se vuelven a pedir.
fn run(input: &mut impl BufRead, output: &mut impl Write) -> io::Result<()> {
    writeln!(
        output,
        "Áreas / Areas (medidas en metros / measurements in meters)"
    )?;
    writeln!(
        output,
        "1. Cuadrado / Square\n2. Triángulo / Triangle\n3. Círculo / Circle\n4. Rectángulo / Rectangle"
    )?;
    // Solo estas cuatro cadenas son opciones válidas; trim permite espacios alrededor.
    let choice = loop {
        let line = read_line(input, output, "Opción / Choice (1-4): ")?;
        match line.trim() {
            "1" | "2" | "3" | "4" => break line.trim().to_owned(),
            _ => writeln!(output, "Opción inválida / Invalid choice: 1, 2, 3, 4.")?,
        }
    };

    // Un match selecciona qué medidas pedir y qué fórmula aplicar; solo calculamos la figura elegida.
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
            // La validación anterior garantiza que nunca lleguemos a esta rama.
            _ => unreachable!("validated menu choice"),
        };
        // Aun con entradas finitas, la multiplicación puede desbordar o redondearse a cero.
        if !area.is_finite() || area <= 0.0 {
            writeln!(
                output,
                "Área fuera de rango; ingresa otras medidas / Area out of range; enter other dimensions."
            )?;
            continue;
        }
        // {:.2} muestra dos decimales sin cambiar el valor calculado; después termina el programa.
        writeln!(output, "{name}: {area:.2} m²")?;
        return Ok(());
    }
}

// main conecta el flujo reutilizable con stdin/stdout; lock mantiene acceso a ambos durante la sesión.
fn main() -> io::Result<()> {
    run(&mut io::stdin().lock(), &mut io::stdout().lock())
}

// Este módulo solo se compila con cargo test, no al ejecutar main normalmente.
#[cfg(test)]
mod tests {
    // super importa las funciones del módulo padre para comprobar sus resultados.
    use super::{circle_area, rectangle_area, square_area, triangle_area};

    // Los decimales pueden redondearse en binario; comprobamos una tolerancia para estos valores pequeños.
    fn assert_close(actual: f64, expected: f64) {
        // abs obtiene la diferencia absoluta; 1e-10 significa 0.0000000001.
        assert!(
            (actual - expected).abs() < 1e-10,
            "expected {expected}, got {actual}"
        );
    }

    // #[test] registra cada caso; se pueden ejecutar todos con cargo test --example leccion17_areas.
    #[test]
    fn square_with_side_four() {
        // 4 × 4 = 16 unidades cuadradas.
        assert_close(square_area(4.0), 16.0);
    }

    // Verifica que la fórmula del triángulo divide entre dos.
    #[test]
    fn triangle_with_base_six_and_height_three() {
        assert_close(triangle_area(6.0, 3.0), 9.0);
    }

    // Un radio de 2 produce aproximadamente 12.566370614359172, antes del formato de pantalla.
    #[test]
    fn circle_with_radius_two() {
        assert_close(circle_area(2.0), 12.566_370_614_359_172);
    }

    // Usamos lados diferentes para distinguir rectángulo y cuadrado.
    #[test]
    fn rectangle_with_width_five_and_height_three() {
        assert_close(rectangle_area(5.0, 3.0), 15.0);
    }

    // Una dimensión nula permite representar un caso degenerado de área cero.
    #[test]
    fn zero_dimensions_give_zero_area() {
        assert_close(square_area(0.0), 0.0);
        assert_close(triangle_area(0.0, 3.0), 0.0);
        assert_close(triangle_area(6.0, 0.0), 0.0);
        assert_close(circle_area(0.0), 0.0);
        assert_close(rectangle_area(0.0, 3.0), 0.0);
        assert_close(rectangle_area(5.0, 0.0), 0.0);
    }

    // Las dimensiones también pueden tener fracciones; no usamos división entera.
    #[test]
    fn fractional_dimensions_are_supported() {
        assert_close(square_area(1.5), 2.25);
        assert_close(triangle_area(2.5, 1.5), 1.875);
        assert_close(circle_area(0.5), 0.785_398_163_397_448_3);
        assert_close(rectangle_area(2.5, 1.5), 3.75);
    }

    // Comprobamos la validación con clases de entradas inválidas, no solo un ejemplo feliz.
    #[test]
    fn rejects_invalid_measurements() {
        for input in [
            "", " ", "hello", "2m", "2,5", "0", "-0", "-2.5", "NaN", "inf", "-inf", "1e999",
        ] {
            assert!(super::parse_positive(input).is_err(), "accepted {input:?}");
        }
        assert_close(super::parse_positive(" 2.5 ").unwrap(), 2.5);
    }

    // Cursor simula stdin y Vec recoge stdout; probamos las cuatro rutas completas del menú.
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

    // Una respuesta inválida no termina el programa ni consume la siguiente medida válida.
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

    // Si stdin se cierra en el menú o durante las medidas, devolvemos error sin bucle infinito.
    #[test]
    fn closed_input_returns_an_error() {
        for input in ["", "1\n", "2\n6\n"] {
            let error = super::run(&mut std::io::Cursor::new(input), &mut Vec::new()).unwrap_err();
            assert_eq!(error.kind(), std::io::ErrorKind::UnexpectedEof);
        }
    }

    // No mostramos infinito ni cero por desbordamiento; volvemos a pedir las medidas.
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

## Retos para continuar

1. Ejecuta las cuatro opciones y confirma los resultados de la tabla. Duplica todas las medidas y comprueba que el área se multiplica por cuatro.
2. Introduce `hola`, una línea vacía, `0`, `-2`, `NaN` e `inf`, y explica qué parte de la validación los rechaza.
3. Añade una opción para calcular a partir del diámetro del círculo, dividiéndolo entre dos antes de llamar a `circle_area`.
4. Modela las figuras con `enum Shape` y un método `area(&self)`.
5. Añade una pregunta para repetir el cálculo sin reiniciar el programa y sus pruebas.

[← Pruebas](../leccion16_testing/_testing.md) · [Índice](../../README.md)
