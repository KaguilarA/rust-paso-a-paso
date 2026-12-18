# 03. Funciones y expresiones

[Español](_functions.md) · [English](_functions.en.md)

[¿Primera vez con Rust? Lee la lección 00](../../docs/es/00_start_here.md). Los comentarios del ejemplo explican las instrucciones y los símbolos al usarlos.

[Guía para ejecutar las lecciones](../../GUIA_EJECUCION.md)

## Qué enseña exactamente este archivo

Este archivo es una lección de Rust: cada operación del ejemplo corresponde a un objetivo observable.

| Sintaxis o bloque | Lo que debes poder explicar o demostrar |
| --- | --- |
| `fn add(left: i32, right: i32)` | Leer nombre, parámetros y tipos de una función. |
| `-> i32` | Reconocer el tipo de retorno. |
| `left + right` | Explicar el retorno implícito y por qué agregar ; cambia el tipo del bloque. |
| `add(2, 3)` | Seguir argumentos hasta el resultado 5 y comprobarlo. |

Para enseñar: pide que se lea el código en orden, se prediga su resultado y se explique el ejercicio sin copiar los comentarios. El código fuente y esta guía forman una sola lección.

## Qué aprenderás

Los parámetros necesitan tipos. `->` indica el retorno. La última expresión sin punto y coma es el valor devuelto. Un bloque también puede producir un valor.

## Paso a paso

1. Abre el [ejemplo](_functions.rs) y lee las operaciones de arriba abajo.
2. Antes de ejecutarlo, predice la salida y explica cada `assert`.
3. Ejecuta el comando y compara el resultado con tu predicción.
4. Modifica el ejemplo con el ejercicio y vuelve a ejecutarlo.

```sh
cargo run --example leccion3_functions
```

```rust
// Los parámetros se separan con comas y requieren tipos; -> i32 declara el tipo devuelto.
fn add(left: i32, right: i32) -> i32 {
    // Sin ;, esta expresión es el retorno implícito. Con ; produciría () y no cumpliría la firma.
    left + right
}

// fn declara una función; main es el punto de entrada; () indica que no recibe parámetros; { abre su cuerpo.
fn main() {
    // Los paréntesis llaman a add con dos argumentos; el valor devuelto se guarda en total.
    let total = add(2, 3);

    // assert_eq! compara los dos argumentos; si difieren, provoca panic. Aquí documenta y comprueba el resultado esperado al ejecutar main.
    assert_eq!(total, 5);

    // println! es una macro: ! distingue su llamada de una función. Imprime una línea; {} formatea valores, {nombre} captura un enlace y {:?} usa Debug.
    println!("2 + 3 = {total}");
}
```

## Practica

Crea una función que convierta Celsius a Fahrenheit.

Explica con tus palabras qué cambió y qué mensaje del compilador te ayudó. No hace falta resolverlo a la primera.

[← Índice](../../README.md) · [Siguiente →](../leccion4_control_flow/_control_flow.md)
