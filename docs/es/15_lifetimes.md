# 15. Lifetimes de referencias

[Español](../es/15_lifetimes.md) · [English](../en/15_lifetimes.md)

## Qué aprenderás

Los lifetimes describen relaciones entre referencias; no alargan la vida de un valor. Aquí el resultado solo puede usarse mientras ambos préstamos de entrada sigan siendo válidos. El compilador suele inferir lifetimes, pero esta firma necesita anotaciones.

## Paso a paso

1. Abre el [ejemplo](../../examples/15_lifetimes.rs) y lee las operaciones de arriba abajo.
2. Antes de ejecutarlo, predice la salida y explica cada `assert`.
3. Ejecuta el comando y compara el resultado con tu predicción.
4. Modifica el ejemplo con el ejercicio y vuelve a ejecutarlo.

```sh
cargo run --example 15_lifetimes
```

```rust
fn longer<'a>(left: &'a str, right: &'a str) -> &'a str {
    if left.len() >= right.len() {
        left
    } else {
        right
    }
}
fn main() {
    let first = String::from("Rust");
    let second = String::from("ownership");
    let result = longer(&first, &second);
    assert_eq!(result, "ownership");
    println!("{result}");
}
```

## Practica

Declara un String dentro de un bloque y observa por qué no puedes usar fuera una referencia que podría apuntarle.

Explica con tus palabras qué cambió y qué mensaje del compilador te ayudó. No hace falta resolverlo a la primera.

[← Índice](../../README.md) · [Siguiente →](16_testing.md)
