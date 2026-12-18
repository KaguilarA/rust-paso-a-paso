# 16. Pruebas unitarias

[Español](../es/16_testing.md) · [English](../en/16_testing.md)

## Qué aprenderás

`#[test]` marca una prueba. `#[cfg(test)]` incluye un módulo solo al probar. `assert_eq!` comprueba resultados. Prueba casos normales y límites; ejecuta `cargo test --all-targets` para incluir los ejemplos.

## Paso a paso

1. Abre el [ejemplo](../../examples/16_testing.rs) y lee las operaciones de arriba abajo.
2. Antes de ejecutarlo, predice la salida y explica cada `assert`.
3. Ejecuta el comando y compara el resultado con tu predicción.
4. Modifica el ejemplo con el ejercicio y vuelve a ejecutarlo.

```sh
cargo run --example 16_testing
```

```rust
fn valid_title(title: &str) -> bool {
    !title.trim().is_empty()
}
fn main() {
    assert!(valid_title("Learn Rust"));
    println!("Run / Ejecuta: cargo test --example 16_testing");
}
#[cfg(test)]
mod tests {
    use super::valid_title;
    #[test]
    fn accepts_a_title() {
        assert!(valid_title("Rust"));
    }
    #[test]
    fn rejects_empty_title() {
        assert!(!valid_title(""));
    }
}
```

## Practica

Añade un caso para un título formado solo por espacios.

Explica con tus palabras qué cambió y qué mensaje del compilador te ayudó. No hace falta resolverlo a la primera.

[← Índice](../../README.md)
