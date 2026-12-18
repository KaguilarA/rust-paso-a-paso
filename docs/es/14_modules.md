# 14. Módulos y visibilidad

[Español](../es/14_modules.md) · [English](../en/14_modules.md)

## Qué aprenderás

`mod` organiza código. Los elementos son privados por defecto; `pub` expone una API. `use` trae nombres al ámbito. Un módulo también puede vivir en otro archivo, por ejemplo `src/tasks.rs`.

## Paso a paso

1. Abre el [ejemplo](../../examples/14_modules.rs) y lee las operaciones de arriba abajo.
2. Antes de ejecutarlo, predice la salida y explica cada `assert`.
3. Ejecuta el comando y compara el resultado con tu predicción.
4. Modifica el ejemplo con el ejercicio y vuelve a ejecutarlo.

```sh
cargo run --example 14_modules
```

```rust
mod learning {
    pub fn greeting(name: &str) -> String {
        format!("{} {name}", prefix())
    }
    fn prefix() -> &'static str {
        "Hello / Hola"
    }
}
use learning::greeting;
fn main() {
    assert_eq!(greeting("Rust"), "Hello / Hola Rust");
    println!("{}", greeting("Rust"));
}
```

## Practica

Mueve el módulo a un archivo aparte dentro de un proyecto creado con `cargo new`.

Explica con tus palabras qué cambió y qué mensaje del compilador te ayudó. No hace falta resolverlo a la primera.

[← Índice](../../README.md) · [Siguiente →](15_lifetimes.md)
