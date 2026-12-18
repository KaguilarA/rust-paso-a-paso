# 04. Condiciones y bucles

[Español](../es/04_control_flow.md) · [English](../en/04_control_flow.md)

## Qué aprenderás

`if` requiere un booleano y puede devolver un valor. `for` recorre iterables. `while` repite mientras se cumple una condición. `loop` continúa hasta `break`.

## Paso a paso

1. Abre el [ejemplo](../../examples/04_control_flow.rs) y lee las operaciones de arriba abajo.
2. Antes de ejecutarlo, predice la salida y explica cada `assert`.
3. Ejecuta el comando y compara el resultado con tu predicción.
4. Modifica el ejemplo con el ejercicio y vuelve a ejecutarlo.

```sh
cargo run --example 04_control_flow
```

```rust
fn main() {
    let mut sum = 0;
    for number in 1..=5 {
        sum += number;
    }
    let label = if sum > 10 { "large" } else { "small" };
    let mut remaining = 2;
    while remaining > 0 {
        remaining -= 1;
    }
    let mut attempts = 0;
    let answer = loop {
        attempts += 1;
        if attempts == 2 {
            break sum * attempts;
        }
    };
    assert_eq!(answer, 30);
    println!("{sum}: {label}, remaining={remaining}");
}
```

## Practica

Suma solo los números pares del 1 al 10.

Explica con tus palabras qué cambió y qué mensaje del compilador te ayudó. No hace falta resolverlo a la primera.

[← Índice](../../README.md) · [Siguiente →](05_ownership.md)
