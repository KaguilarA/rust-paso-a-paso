# 17. Ejercicio: áreas de figuras

[Español](../es/17_areas.md) · [English](../en/17_areas.md)

## Qué vamos a construir

Un programa que calcula el área de un cuadrado, un triángulo, un círculo y un rectángulo. El área indica cuánto espacio ocupa una superficie; el perímetro mide su contorno. Si las longitudes están en metros, el área estará en metros cuadrados (m²).

Aplicaremos variables, funciones, parámetros, retornos, operaciones matemáticas, importaciones, formato de salida y pruebas. Puedes comenzar después de la lección 03; vuelve a la 16 para entender las pruebas. Si es tu primer programa, lee [Rust desde cero](00_start_here.md).

## Fórmulas y predicciones

| Figura | Datos necesarios | Fórmula | Datos del ejemplo | Área esperada |
| --- | --- | --- | --- | --- |
| Cuadrado | Lado | lado × lado | 4 m | 16 m² |
| Triángulo | Base y altura perpendicular | base × altura / 2 | 6 m y 3 m | 9 m² |
| Círculo | Radio | π × radio × radio | 2 m | ≈ 12.566370614359172 m² |
| Rectángulo | Ancho y altura | ancho × altura | 5 m y 3 m | 15 m² |

La altura del triángulo es perpendicular a la base; no es necesariamente uno de los lados. El radio es la mitad del diámetro. π es una constante matemática: la importamos de `std::f64::consts::PI`, en vez de escribir 3.14.

## Paso a paso

1. Escribe las cuatro fórmulas en papel y predice sus resultados con la tabla.
2. Abre [17_areas.rs](../../examples/17_areas.rs). Identifica cada nombre después de `fn`, sus parámetros después de `:` y su retorno después de `->`.
3. Observa que cada función devuelve su última expresión sin `;`. No imprime ni lee datos: solo recibe medidas y devuelve un área.
4. Busca `main`. Sus variables contienen medidas en metros; cada llamada pasa valores a una función.
5. Ejecuta el ejemplo desde la raíz del repositorio y compara la salida.
6. Cambia el lado del cuadrado a `1.5`, predice `2.25` y vuelve a ejecutar.
7. Ejecuta las pruebas: cubren las cuatro figuras, dimensiones cero y fraccionarias.

```sh
cargo run --example 17_areas
cargo test --example 17_areas
```

## Salida esperada

```text
Cuadrado / Square: 16.00 m²
Triángulo / Triangle: 9.00 m²
Círculo / Circle: 12.57 m²
Rectángulo / Rectangle: 15.00 m²
```

## Sintaxis y precisión

- `fn square_area(side: f64) -> f64`: una función recibe un número de punto flotante de 64 bits y devuelve otro. `f64` permite fracciones, pero muchas cantidades decimales son aproximadas en binario.
- `base * height / 2.0`: `*` multiplica, `/` divide y `2.0` es decimal. Con enteros, la división descartaría la parte fraccionaria.
- `PI * radius * radius`: calcula el cuadrado multiplicando. `^` es XOR para tipos que lo admiten, no exponenciación; no sirve para elevar un `f64`.
- `println!("... {:.2}", area)`: muestra dos decimales; no redondea el valor almacenado. El círculo se calcula con precisión `f64` y se presenta como `12.57`.
- `(actual - expected).abs() < 1e-10`: compara el error absoluto con una tolerancia de 0.0000000001, adecuada para los valores pequeños de estas pruebas. Una tolerancia universal no sirve para todas las magnitudes.

## Supuestos del ejercicio

Las medidas deben ser finitas, no negativas y suficientemente pequeñas para que los cálculos quepan en `f64`. Usamos cero como caso degenerado de área cero. Estas funciones iniciales **no validan** negativos, NaN, infinito ni desbordamiento. `f64` tampoco expresa unidades: mezclar centímetros con metros sería un error del modelo, aunque compile. La salida es un cálculo a partir de medidas dadas, no una medición con sensor ni un menú interactivo.

## Código comentado

```rust
// use importa π de la biblioteca estándar; evitamos inventar una aproximación como 3.14.
use std::f64::consts::PI;

// Contrato: dimensiones finitas, no negativas y suficientemente pequeñas para que el área quepa en f64.
// Este primer ejercicio no valida entradas; la guía propone añadir Result como ampliación.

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

// main inicia el ejemplo; cambia estos valores para experimentar, usando metros en todos.
fn main() {
    // let crea enlaces inmutables; sus nombres explican el papel de cada medida.
    let side = 4.0;
    let base = 6.0;
    let triangle_height = 3.0;
    let radius = 2.0;
    let width = 5.0;
    let rectangle_height = 3.0;

    // Las llamadas calculan con precisión f64; {:.2} solo muestra dos decimales, no cambia el valor.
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

    // #[test] registra cada caso; se pueden ejecutar todos con cargo test --example 17_areas.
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
}
```

## Retos para continuar

1. Antes de cambiar el código, predice las cuatro áreas si duplicas todas las dimensiones. Comprueba que cada área se multiplica por cuatro.
2. Añade casos de prueba para un círculo de radio `1.0` y un rectángulo de `2.5` por `4.0`.
3. Crea una función que reciba un diámetro y llame a `circle_area` con la mitad.
4. Tras estudiar la lección 10, devuelve `Result<f64, ...>` y rechaza medidas negativas, no finitas y resultados no finitos. Añade sus pruebas.
5. Tras estudiar structs, enums y métodos, modela las cuatro figuras con un `enum Shape` y un método `area(&self)` que use `match`.
6. Como ampliación, pide las dimensiones por terminal y trata errores al convertir texto a números.

[← Pruebas](16_testing.md) · [Índice](../../README.md)
