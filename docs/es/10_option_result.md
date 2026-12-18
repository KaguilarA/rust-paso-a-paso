# 10. Ausencias y errores

[Español](../es/10_option_result.md) · [English](../en/10_option_result.md)

## Qué aprenderás

`Option<T>` representa presencia o ausencia. `Result<T, E>` representa éxito o error. `?` devuelve temprano el error en una función compatible. Usa `match` para tratar ambos casos sin provocar un panic.

## Paso a paso

1. Abre el [ejemplo](../../examples/10_option_result.rs) y lee las operaciones de arriba abajo.
2. Antes de ejecutarlo, predice la salida y explica cada `assert`.
3. Ejecuta el comando y compara el resultado con tu predicción.
4. Modifica el ejemplo con el ejercicio y vuelve a ejecutarlo.

```sh
cargo run --example 10_option_result
```

```rust
fn double(input: &str) -> Result<u32, std::num::ParseIntError> {
    let value = input.parse::<u16>()?;
    Ok(u32::from(value) * 2)
}
fn main() {
    let items = ["Rust"];
    match items.get(1) {
        Some(item) => println!("{item}"),
        None => println!("No item / Sin elemento"),
    }
    assert_eq!(double("21"), Ok(42));
    assert!(double("oops").is_err());
    match double("21") {
        Ok(value) => println!("{value}"),
        Err(error) => println!("Error: {error}"),
    }
}
```

## Practica

Prueba una entrada vacía, una negativa y otra que no sea un número.

Explica con tus palabras qué cambió y qué mensaje del compilador te ayudó. No hace falta resolverlo a la primera.

[← Índice](../../README.md) · [Siguiente →](11_collections.md)
