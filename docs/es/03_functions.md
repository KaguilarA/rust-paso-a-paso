# 03. Funciones y expresiones

[Español](../es/03_functions.md) · [English](../en/03_functions.md)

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
fn add(left: i32, right: i32) -> i32 {
    left + right
}
fn main() {
    let total = add(2, 3);
    assert_eq!(total, 5);
    println!("2 + 3 = {total}");
}
```

## Practica

Crea una función que convierta Celsius a Fahrenheit.

Explica con tus palabras qué cambió y qué mensaje del compilador te ayudó. No hace falta resolverlo a la primera.

[← Índice](../../README.md) · [Siguiente →](04_control_flow.md)
