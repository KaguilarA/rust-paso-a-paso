# 02. Tipos de datos

[Español](../es/02_types.md) · [English](../en/02_types.md)

## Qué aprenderás

Rust infiere muchos tipos. Usa anotaciones para hacer explícita una decisión. Las tuplas combinan tipos; los arrays tienen longitud fija y elementos del mismo tipo.

## Paso a paso

1. Abre el [ejemplo](../../examples/02_types.rs) y lee las operaciones de arriba abajo.
2. Antes de ejecutarlo, predice la salida y explica cada `assert`.
3. Ejecuta el comando y compara el resultado con tu predicción.
4. Modifica el ejemplo con el ejercicio y vuelve a ejecutarlo.

```sh
cargo run --example 02_types
```

```rust
fn main() {
    let age: u8 = 30;
    let price: f64 = 9.5;
    let active: bool = true;
    let initial: char = 'R';
    let pair = (age, active);
    let (years, enabled) = pair;
    let scores: [i32; 3] = [10, 20, 30];
    assert_eq!(scores.len(), 3);
    println!("{years} {enabled} {price} {initial}");
}
```

## Practica

Agrega un booleano y desestructura una tupla de tres elementos.

Explica con tus palabras qué cambió y qué mensaje del compilador te ayudó. No hace falta resolverlo a la primera.

[← Índice](../../README.md) · [Siguiente →](03_functions.md)
