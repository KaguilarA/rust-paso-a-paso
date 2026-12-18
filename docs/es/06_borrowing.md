# 06. Referencias y préstamos

[Español](../es/06_borrowing.md) · [English](../en/06_borrowing.md)

## Qué aprenderás

`&T` permite leer sin tomar propiedad. `&mut T` permite modificar. Mientras una referencia mutable está activa, no puedes tener otras referencias al mismo valor. Los préstamos terminan tras su último uso.

## Paso a paso

1. Abre el [ejemplo](../../examples/06_borrowing.rs) y lee las operaciones de arriba abajo.
2. Antes de ejecutarlo, predice la salida y explica cada `assert`.
3. Ejecuta el comando y compara el resultado con tu predicción.
4. Modifica el ejemplo con el ejercicio y vuelve a ejecutarlo.

```sh
cargo run --example 06_borrowing
```

```rust
fn byte_length(text: &str) -> usize {
    text.len()
}
fn append_mark(text: &mut String) {
    text.push('!');
}
fn main() {
    let mut text = String::from("Rust");
    assert_eq!(byte_length(&text), 4);
    append_mark(&mut text);
    println!("{text}");
}
```

## Practica

Agrega una función que reciba `&str` y cuente sus caracteres con `chars().count()`.

Explica con tus palabras qué cambió y qué mensaje del compilador te ayudó. No hace falta resolverlo a la primera.

[← Índice](../../README.md) · [Siguiente →](07_strings_slices.md)
