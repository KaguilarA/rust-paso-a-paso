# 16. Pruebas unitarias

[Español](_testing.md) · [English](_testing.en.md)

[¿Primera vez con Rust? Lee la lección 00](../../docs/es/00_start_here.md). Los comentarios del ejemplo explican las instrucciones y los símbolos al usarlos.

[Guía para ejecutar las lecciones](../../GUIA_EJECUCION.md)

## Qué enseña exactamente este archivo

Este archivo es una lección de Rust: cada operación del ejemplo corresponde a un objetivo observable.

| Sintaxis o bloque | Lo que debes poder explicar o demostrar |
| --- | --- |
| `trim(); is_empty(); !` | Definir y explicar la regla de un título válido. |
| `#[cfg(test)]; mod tests` | Separar código de prueba del ejecutable habitual. |
| `use super::valid_title` | Acceder a la función del módulo padre desde las pruebas. |
| `#[test]; assert!` | Comprobar un título válido y una entrada vacía con cargo test. |

Para enseñar: pide que se lea el código en orden, se prediga su resultado y se explique el ejercicio sin copiar los comentarios. El código fuente y esta guía forman una sola lección.

## Qué aprenderás

`#[test]` marca una prueba. `#[cfg(test)]` incluye un módulo solo al probar. `assert_eq!` comprueba resultados. Prueba casos normales y límites; ejecuta `cargo test --all-targets` para incluir los ejemplos.

## Paso a paso

1. Abre el [ejemplo](_testing.rs) y lee las operaciones de arriba abajo.
2. Antes de ejecutarlo, predice la salida y explica cada `assert`.
3. Ejecuta el comando y compara el resultado con tu predicción.
4. Modifica el ejemplo con el ejercicio y vuelve a ejecutarlo.

```sh
cargo run --example leccion16_testing
```

```rust
// Una función pequeña y sin efectos secundarios resulta fácil de comprobar con entradas conocidas.
fn valid_title(title: &str) -> bool {
    // trim ignora espacios de los extremos; is_empty comprueba vacío; ! niega el bool. El resultado se devuelve sin ;.
    !title.trim().is_empty()
}

// fn declara una función; main es el punto de entrada; () indica que no recibe parámetros; { abre su cuerpo.
fn main() {
    // assert! exige una expresión booleana verdadera; si es falsa provoca panic y señala una expectativa incumplida.
    assert!(valid_title("Learn Rust"));

    // println! es una macro: ! distingue su llamada de una función. Imprime una línea; {} formatea valores, {nombre} captura un enlace y {:?} usa Debug.
    println!("Run / Ejecuta: cargo test --example leccion16_testing");
}

// Compilación condicional: este módulo solo se incluye al compilar pruebas.
#[cfg(test)]
// Agrupamos las pruebas en un módulo separado del código que usan los ejemplos.
mod tests {
    // super apunta al módulo padre; importamos allí la función que queremos probar.
    use super::valid_title;

    // Este atributo registra la siguiente función como prueba para cargo test.
    #[test]
    // El nombre expresa el comportamiento esperado para una entrada válida.
    fn accepts_a_title() {
        // assert! exige una expresión booleana verdadera; si es falsa provoca panic y señala una expectativa incumplida.
        assert!(valid_title("Rust"));
    }

    // Este atributo registra la siguiente función como prueba para cargo test.
    #[test]
    // Probamos también el límite de una cadena vacía, no solo el caso correcto.
    fn rejects_empty_title() {
        // La entrada vacía debe devolver false; ! lo invierte para que assert reciba true.
        assert!(!valid_title(""));
    }
}
```

## Practica

Añade un caso para un título formado solo por espacios.

Explica con tus palabras qué cambió y qué mensaje del compilador te ayudó. No hace falta resolverlo a la primera.

[← Índice](../../README.md) · [Siguiente: áreas →](../leccion17_areas/_areas.md)
