# Rust paso a paso 🦀

[Español](README.md) · [English](README.en.md)

Aprendiendo Rust en público y explicando cada concepto con ejemplos pequeños. Este repositorio es mi cuaderno de práctica: estudio, pruebo y comparto lo que voy entendiendo. Las lecciones son una base para practicar, no una afirmación de dominio del lenguaje.

Cada tema tiene un Markdown en español, otro en inglés y un archivo Rust ejecutable compartido. Sin dependencias externas.

Empieza por [Rust desde cero](docs/es/00_start_here.md): herramientas, sintaxis, primer programa y lectura de errores. Todos los ejemplos incluyen comentarios ES/EN; cada lección muestra el código comentado en su propio idioma.

## Cómo empezar

Instala Rust con [rustup](https://rustup.rs/). Desde la raíz del repositorio:

```sh
cargo run --example 01_variables
cargo check --all-targets
cargo test --all-targets
```

Sigue las lecciones en orden. Lee, predice la salida, ejecuta, cambia algo y explica el resultado. Los `assert` de cada `main` se ejecutan con `cargo run`; `cargo test` ejecuta las pruebas marcadas con `#[test]`.

## Ruta de aprendizaje

| Paso | Tema | Ejemplo |
| --- | --- | --- |
| 01 | [Variables y mutabilidad](docs/es/01_variables.md) | [01_variables.rs](examples/01_variables.rs) |
| 02 | [Tipos de datos](docs/es/02_types.md) | [02_types.rs](examples/02_types.rs) |
| 03 | [Funciones y expresiones](docs/es/03_functions.md) | [03_functions.rs](examples/03_functions.rs) |
| 04 | [Condiciones y bucles](docs/es/04_control_flow.md) | [04_control_flow.rs](examples/04_control_flow.rs) |
| 05 | [Ownership y movimientos](docs/es/05_ownership.md) | [05_ownership.rs](examples/05_ownership.rs) |
| 06 | [Referencias y préstamos](docs/es/06_borrowing.md) | [06_borrowing.rs](examples/06_borrowing.rs) |
| 07 | [Strings y slices](docs/es/07_strings_slices.md) | [07_strings_slices.rs](examples/07_strings_slices.rs) |
| 08 | [Modelos de datos: structs y métodos](docs/es/08_data_models.md) | [08_data_models.rs](examples/08_data_models.rs) |
| 09 | [Enums y pattern matching](docs/es/09_enums_match.md) | [09_enums_match.rs](examples/09_enums_match.rs) |
| 10 | [Ausencias y errores](docs/es/10_option_result.md) | [10_option_result.rs](examples/10_option_result.rs) |
| 11 | [Colecciones](docs/es/11_collections.md) | [11_collections.rs](examples/11_collections.rs) |
| 12 | [Traits y genéricos](docs/es/12_traits_generics.md) | [12_traits_generics.rs](examples/12_traits_generics.rs) |
| 13 | [Iteradores y closures](docs/es/13_iterators_closures.md) | [13_iterators_closures.rs](examples/13_iterators_closures.rs) |
| 14 | [Módulos y visibilidad](docs/es/14_modules.md) | [14_modules.rs](examples/14_modules.rs) |
| 15 | [Lifetimes de referencias](docs/es/15_lifetimes.md) | [15_lifetimes.rs](examples/15_lifetimes.rs) |
| 16 | [Pruebas unitarias](docs/es/16_testing.md) | [16_testing.rs](examples/16_testing.rs) |

## Mi práctica

Usa la [bitácora](docs/es/learning-log.md) para registrar experimentos reales, dudas y errores. Los ejercicios se dejan abiertos para aprender haciendo. Próximas ampliaciones: un gestor de tareas por terminal, archivos, concurrencia y async/await.

## Verificación

```sh
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
```

GitHub Actions comprueba formato, Clippy, pruebas y ejecución de todos los ejemplos.

## Referencias

- [The Rust Programming Language](https://doc.rust-lang.org/book/)
- [Rust by Example](https://doc.rust-lang.org/rust-by-example/)
- [Rust standard library](https://doc.rust-lang.org/std/)
