# 03. Funciones y expresiones

[Español](../es/03_functions.md) · [English](../en/03_functions.md)

[¿Primera vez con Rust? Lee la lección 00](00_start_here.md). Los comentarios del ejemplo explican las instrucciones y los símbolos al usarlos.

## Qué aprenderás

Los parámetros necesitan tipos. `->` indica el retorno. La última expresión sin punto y coma es el valor devuelto. Un bloque también puede producir un valor.

## Paso a paso

1. Abre el [ejemplo](../../examples/03_functions.rs) y lee las operaciones de arriba abajo.
2. Antes de ejecutarlo, predice la salida y explica cada `assert`.
3. Ejecuta el comando y compara el resultado con tu predicción.
4. Modifica el ejemplo con el ejercicio y vuelve a ejecutarlo.

```sh
cargo run --example 03_functions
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

[← Índice](../../README.md) · [Siguiente →](04_control_flow.md)
