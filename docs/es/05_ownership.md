# 05. Ownership y movimientos

[Español](../es/05_ownership.md) · [English](../en/05_ownership.md)

## Qué aprenderás

Cada valor tiene un propietario. Asignar un `String` a otro enlace mueve su propiedad; el enlace anterior deja de poder usarse. `clone` copia los datos explícitamente. Tipos como `i32` implementan `Copy`.

## Paso a paso

1. Abre el [ejemplo](../../examples/05_ownership.rs) y lee las operaciones de arriba abajo.
2. Antes de ejecutarlo, predice la salida y explica cada `assert`.
3. Ejecuta el comando y compara el resultado con tu predicción.
4. Modifica el ejemplo con el ejercicio y vuelve a ejecutarlo.

```sh
cargo run --example 05_ownership
```

```rust
fn main() {
    let original = String::from("Rust");
    let moved = original;
    // println!("{original}"); // E0382: value moved / valor movido
    let cloned = moved.clone();
    let number = 42;
    let copied = number;
    assert_eq!(moved, cloned);
    println!("{moved}, {cloned}, {number}, {copied}");
}
```

## Practica

Intenta imprimir `original` después del movimiento, lee el error y luego usa `clone` antes del movimiento.

Explica con tus palabras qué cambió y qué mensaje del compilador te ayudó. No hace falta resolverlo a la primera.

[← Índice](../../README.md) · [Siguiente →](06_borrowing.md)
