# 13. Iteradores y closures

[Español](../es/13_iterators_closures.md) · [English](../en/13_iterators_closures.md)

## Qué aprenderás

Una closure es una función anónima que puede capturar su entorno. Los adaptadores de iteradores como `filter` y `map` son perezosos: un consumidor como `collect` o `sum` realiza el trabajo.

## Paso a paso

1. Abre el [ejemplo](../../examples/13_iterators_closures.rs) y lee las operaciones de arriba abajo.
2. Antes de ejecutarlo, predice la salida y explica cada `assert`.
3. Ejecuta el comando y compara el resultado con tu predicción.
4. Modifica el ejemplo con el ejercicio y vuelve a ejecutarlo.

```sh
cargo run --example 13_iterators_closures
```

```rust
fn main() {
    let numbers = [1, 2, 3, 4, 5];
    let factor = 3;
    let result: Vec<i32> = numbers
        .iter()
        .copied()
        .filter(|number| number % 2 == 0)
        .map(|number| number * factor)
        .collect();
    assert_eq!(result, vec![6, 12]);
    println!("{result:?}");
}
```

## Practica

Filtra números mayores que un umbral capturado por una closure.

Explica con tus palabras qué cambió y qué mensaje del compilador te ayudó. No hace falta resolverlo a la primera.

[← Índice](../../README.md) · [Siguiente →](14_modules.md)
