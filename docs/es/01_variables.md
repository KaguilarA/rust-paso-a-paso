# 01. Variables y mutabilidad

[Español](../es/01_variables.md) · [English](../en/01_variables.md)

## Qué aprenderás

Declara con `let`. Los enlaces son inmutables salvo que uses `mut`. Shadowing crea un enlace nuevo, incluso de otro tipo. Una constante requiere un tipo explícito.

## Paso a paso

1. Abre el [ejemplo](../../examples/01_variables.rs) y lee las operaciones de arriba abajo.
2. Antes de ejecutarlo, predice la salida y explica cada `assert`.
3. Ejecuta el comando y compara el resultado con tu predicción.
4. Modifica el ejemplo con el ejercicio y vuelve a ejecutarlo.

```sh
cargo run --example 01_variables
```

```rust
const LIMIT: u32 = 10;
fn main() {
    let mut count = 1;
    count += 1;
    let label = "Rust";
    let label = label.len();
    assert_eq!(count, 2);
    println!("count={count}, length={label}, limit={LIMIT}");
}
```

## Practica

Cambia el contador y convierte un texto en su longitud usando shadowing.

Explica con tus palabras qué cambió y qué mensaje del compilador te ayudó. No hace falta resolverlo a la primera.

[← Índice](../../README.md) · [Siguiente →](02_types.md)
