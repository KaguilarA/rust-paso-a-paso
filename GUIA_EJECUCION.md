# Guía para ejecutar cada lección

[Español](GUIA_EJECUCION.md) · [English](RUNNING.en.md)

## Preparación

Instala [Rust con rustup](https://rustup.rs/), abre una terminal y entra en la carpeta raíz del repositorio, donde está `Cargo.toml`.

```powershell
cd C:\Users\kevin\Repositories\rust-paso-a-paso
rustc --version
cargo --version
```

La primera ejecución compila el ejemplo. No ejecutes los comandos desde la carpeta de una lección: usa siempre la raíz. Cada `main` es independiente.

## Ejecutar las 19 lecciones

| Lección y guía de enseñanza | Comando desde la raíz |
| --- | --- |
| [01. Variables y mutabilidad](example/leccion1_variables/_variables.md) | `cargo run --example leccion1_variables` |
| [02. Tipos de datos](example/leccion2_types/_types.md) | `cargo run --example leccion2_types` |
| [03. Funciones y expresiones](example/leccion3_functions/_functions.md) | `cargo run --example leccion3_functions` |
| [04. Condiciones y bucles](example/leccion4_control_flow/_control_flow.md) | `cargo run --example leccion4_control_flow` |
| [05. Ownership y movimientos](example/leccion5_ownership/_ownership.md) | `cargo run --example leccion5_ownership` |
| [06. Referencias y préstamos](example/leccion6_borrowing/_borrowing.md) | `cargo run --example leccion6_borrowing` |
| [07. Strings y slices](example/leccion7_strings_slices/_strings_slices.md) | `cargo run --example leccion7_strings_slices` |
| [08. Modelos de datos: structs y métodos](example/leccion8_data_models/_data_models.md) | `cargo run --example leccion8_data_models` |
| [09. Enums y pattern matching](example/leccion9_enums_match/_enums_match.md) | `cargo run --example leccion9_enums_match` |
| [10. Ausencias y errores](example/leccion10_option_result/_option_result.md) | `cargo run --example leccion10_option_result` |
| [11. Colecciones](example/leccion11_collections/_collections.md) | `cargo run --example leccion11_collections` |
| [12. Traits y genéricos](example/leccion12_traits_generics/_traits_generics.md) | `cargo run --example leccion12_traits_generics` |
| [13. Iteradores y closures](example/leccion13_iterators_closures/_iterators_closures.md) | `cargo run --example leccion13_iterators_closures` |
| [14. Módulos y visibilidad](example/leccion14_modules/_modules.md) | `cargo run --example leccion14_modules` |
| [15. Lifetimes de referencias](example/leccion15_lifetimes/_lifetimes.md) | `cargo run --example leccion15_lifetimes` |
| [16. Pruebas unitarias](example/leccion16_testing/_testing.md) | `cargo run --example leccion16_testing` |
| [17. Ejercicio: áreas de figuras](example/leccion17_areas/_areas.md) | `cargo run --example leccion17_areas` |
| leccion18_oop_vs_dop | `cargo run --example leccion18_oop_vs_dop` |
| leccion19_memory | `cargo run --example leccion19_memory` |

Las lecciones 1–16 imprimen resultados y terminan sin pedir datos. La 17 es interactiva: selecciona `1` cuadrado, `2` triángulo, `3` círculo o `4` rectángulo y pulsa Enter. Introduce las medidas positivas en metros con punto decimal (por ejemplo `2.5`). Las entradas inválidas se vuelven a pedir. Al mostrar el área termina; ejecútala de nuevo para otro cálculo.

## Comprobar y probar

```sh
cargo check --example leccion1_variables
cargo test --example leccion16_testing
cargo test --example leccion17_areas
cargo test --all-targets
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
```

`cargo check` comprueba sin ejecutar. `cargo run` ejecuta `main`, incluidos sus `assert`. `cargo test` ejecuta funciones `#[test]`: las lecciones 16 y 17 tienen pruebas; las demás pueden mostrar cero pruebas. El número cero no demuestra que se haya ejecutado su `main`.

## Cómo leer las rutas

```text
example/
  leccion1_variables/
    _variables.rs
    _variables.md
    _variables.en.md
  leccion2_types/
    _types.rs
    _types.md
    _types.en.md
```

La carpeta indica orden y tema. El `.rs` contiene código con comentarios ES/EN; `.md` enseña en español y `.en.md` en inglés. Cada guía indica exactamente qué enseña el código, cómo leerlo y qué practicar. Cargo usa las entradas `[[example]]` de `Cargo.toml`: `name` es lo que escribes después de `--example` y `path` es el archivo real. No uses `_variables` como nombre de ejecución ni los nombres numéricos antiguos.

## Si algo falla

- Si no encuentra `Cargo.toml`, vuelve a la raíz.
- Si no existe el ejemplo, copia el nombre completo de la tabla; los comandos antiguos como `01_variables` ya no se usan.
- Si el compilador señala un error, revisa archivo y línea, corrige y vuelve a ejecutar.
- Si el menú parece estar esperando, escribe la opción o medida y presiona Enter.

[Volver al README](README.md)
