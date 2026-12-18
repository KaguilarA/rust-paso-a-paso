# 11. Colecciones

[Español](_collections.md) · [English](_collections.en.md)

[¿Primera vez con Rust? Lee la lección 00](../../docs/es/00_start_here.md). Los comentarios del ejemplo explican las instrucciones y los símbolos al usarlos.

[Guía para ejecutar las lecciones](../../GUIA_EJECUCION.md)

## Qué enseña exactamente este archivo

Este archivo es una lección de Rust: cada operación del ejemplo corresponde a un objetivo observable.

| Sintaxis o bloque | Lo que debes poder explicar o demostrar |
| --- | --- |
| `vec!; push` | Crear una secuencia que crece. |
| `HashMap; use` | Importar y construir una asociación entre claves y contadores. |
| `for topic in &topics` | Recorrer sin consumir el Vec. |
| `entry; or_insert; *` | Descomponer la actualización de un contador y comprobarlo con get. |

Para enseñar: pide que se lea el código en orden, se prediga su resultado y se explique el ejercicio sin copiar los comentarios. El código fuente y esta guía forman una sola lección.

## Qué aprenderás

`Vec<T>` almacena una secuencia que puede crecer. `HashMap<K, V>` asocia claves y valores. `get` devuelve `Option`, y `entry` permite insertar o actualizar una entrada.

## Paso a paso

1. Abre el [ejemplo](_collections.rs) y lee las operaciones de arriba abajo.
2. Antes de ejecutarlo, predice la salida y explica cada `assert`.
3. Ejecuta el comando y compara el resultado con tu predicción.
4. Modifica el ejemplo con el ejercicio y vuelve a ejecutarlo.

```sh
cargo run --example leccion11_collections
```

```rust
// use trae HashMap al ámbito; std es la biblioteca estándar y :: separa partes de la ruta.
use std::collections::HashMap;

// fn declara una función; main es el punto de entrada; () indica que no recibe parámetros; { abre su cuerpo.
fn main() {
    // vec! construye un Vec que puede crecer; aquí contiene vistas &str de literales.
    let mut topics = vec!["variables", "functions"];
    // push agrega un elemento al final y necesita acceso mutable al Vec.
    topics.push("ownership");

    // Rust infiere HashMap<&str, i32> a partir de las operaciones que siguen.
    let mut counts = HashMap::new();
    // Recorremos prestando el Vec para conservarlo; cada topic es &&str.

    for topic in &topics {
        // *topic obtiene &str; entry busca la clave; or_insert(0) entrega &mut i32; el * exterior modifica ese contador.
        *counts.entry(*topic).or_insert(0) += 1;
    }

    // assert_eq! compara los dos argumentos; si difieren, provoca panic. Aquí documenta y comprueba el resultado esperado al ejecutar main.
    assert_eq!(counts.get("ownership"), Some(&1));

    // println! es una macro: ! distingue su llamada de una función. Imprime una línea; {} formatea valores, {nombre} captura un enlace y {:?} usa Debug.
    println!("{topics:?}");
}
```

## Practica

Cuenta cuántas veces aparece cada palabra de una lista.

Explica con tus palabras qué cambió y qué mensaje del compilador te ayudó. No hace falta resolverlo a la primera.

[← Índice](../../README.md) · [Siguiente →](../leccion12_traits_generics/_traits_generics.md)
