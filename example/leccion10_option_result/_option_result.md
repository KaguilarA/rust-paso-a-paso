# 10. Ausencias y errores

[Español](_option_result.md) · [English](_option_result.en.md)

[¿Primera vez con Rust? Lee la lección 00](../../docs/es/00_start_here.md). Los comentarios del ejemplo explican las instrucciones y los símbolos al usarlos.

[Guía para ejecutar las lecciones](../../GUIA_EJECUCION.md)

## Qué enseña exactamente este archivo

Este archivo es una lección de Rust: cada operación del ejemplo corresponde a un objetivo observable.

| Sintaxis o bloque | Lo que debes poder explicar o demostrar |
| --- | --- |
| `Option; Some; None` | Manejar una búsqueda sin elemento sin usar null. |
| `Result; Ok; Err` | Separar un resultado correcto de un error de conversión. |
| `parse::<u16>(); ?` | Elegir el tipo de conversión y propagar el error temprano. |
| `u32::from(value)` | Ampliar el tipo antes de multiplicar y explicar por qué cabe el resultado. |

Para enseñar: pide que se lea el código en orden, se prediga su resultado y se explique el ejercicio sin copiar los comentarios. El código fuente y esta guía forman una sola lección.

## Qué aprenderás

`Option<T>` representa presencia o ausencia. `Result<T, E>` representa éxito o error. `?` devuelve temprano el error en una función compatible. Usa `match` para tratar ambos casos sin provocar un panic.

## Paso a paso

1. Abre el [ejemplo](_option_result.rs) y lee las operaciones de arriba abajo.
2. Antes de ejecutarlo, predice la salida y explica cada `assert`.
3. Ejecuta el comando y compara el resultado con tu predicción.
4. Modifica el ejemplo con el ejercicio y vuelve a ejecutarlo.

```sh
cargo run --example leccion10_option_result
```

```rust
// Result<T, E> contiene Ok(T) o Err(E); :: recorre la ruta del tipo de error en la biblioteca estándar.
fn double(input: &str) -> Result<u32, std::num::ParseIntError> {
    // ::<u16> fija el tipo que parse intenta leer; ? extrae Ok o devuelve Err temprano desde double.
    let value = input.parse::<u16>()?;
    // Convertimos u16 a u32 antes de multiplicar: incluso 65535 * 2 cabe. Ok envuelve el éxito.
    Ok(u32::from(value) * 2)
}

// fn declara una función; main es el punto de entrada; () indica que no recibe parámetros; { abre su cuerpo.
fn main() {
    // Solo hay un elemento, situado en el índice cero.
    let items = ["Rust"];
    // get usa un índice desde cero y devuelve Option; aquí devuelve None sin provocar panic.
    match items.get(1) {
        // Some contiene el valor encontrado; item lo enlaza dentro de esta rama.
        Some(item) => println!("{item}"),
        // None representa ausencia explícita; no es null ni una excepción.
        None => println!("No item / Sin elemento"),
    }

    // assert_eq! compara los dos argumentos; si difieren, provoca panic. Aquí documenta y comprueba el resultado esperado al ejecutar main.
    assert_eq!(double("21"), Ok(42));

    // La entrada inválida produce Err; is_err devuelve true y assert comprueba ese resultado.
    assert!(double("oops").is_err());

    // Tratamos explícitamente el resultado en vez de asumir que siempre es correcto.
    match double("21") {
        // Si la operación tuvo éxito, extraemos e imprimimos su valor.
        Ok(value) => println!("{value}"),
        // Si falló, extraemos e imprimimos el error para poder diagnosticarlo.
        Err(error) => println!("Error: {error}"),
    }
}
```

## Practica

Prueba una entrada vacía, una negativa y otra que no sea un número.

Explica con tus palabras qué cambió y qué mensaje del compilador te ayudó. No hace falta resolverlo a la primera.

[← Índice](../../README.md) · [Siguiente →](../leccion11_collections/_collections.md)
