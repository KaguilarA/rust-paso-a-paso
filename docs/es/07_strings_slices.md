# 07. Strings y slices

[Español](../es/07_strings_slices.md) · [English](../en/07_strings_slices.md)

## Qué aprenderás

`String` posee texto UTF-8 y puede crecer. `&str` es una vista de texto prestada. `&[T]` es una vista de una secuencia. `len()` cuenta bytes en texto; un índice de corte debe estar en un límite UTF-8 válido.

## Paso a paso

1. Abre el [ejemplo](../../examples/07_strings_slices.rs) y lee las operaciones de arriba abajo.
2. Antes de ejecutarlo, predice la salida y explica cada `assert`.
3. Ejecuta el comando y compara el resultado con tu predicción.
4. Modifica el ejemplo con el ejercicio y vuelve a ejecutarlo.

```sh
cargo run --example 07_strings_slices
```

```rust
fn main() {
    let text = String::from("café");
    let view: &str = &text;
    let numbers = [1, 2, 3, 4];
    let middle: &[i32] = &numbers[1..3];
    assert_eq!(view.len(), 5);
    assert_eq!(view.chars().count(), 4);
    assert_eq!(middle, &[2, 3]);
    println!("{view}: {middle:?}");
}
```

## Practica

Compara bytes y caracteres de "café". Evita cortar dentro de la é.

Explica con tus palabras qué cambió y qué mensaje del compilador te ayudó. No hace falta resolverlo a la primera.

[← Índice](../../README.md) · [Siguiente →](08_data_models.md)
