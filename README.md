# Rust paso a paso 🦀

[Español](README.md) · [English](README.en.md)

Aprendiendo Rust en público y explicando cada concepto con ejemplos pequeños. Este repositorio es mi cuaderno de práctica: estudio, pruebo y comparto lo que voy entendiendo. Las lecciones son una base para practicar, no una afirmación de dominio del lenguaje.

Cada tema tiene un Markdown en español, otro en inglés y un archivo Rust ejecutable compartido. Sin dependencias externas.

Empieza por [Rust desde cero](docs/es/00_start_here.md): herramientas, sintaxis, primer programa y lectura de errores. Todos los ejemplos incluyen comentarios ES/EN; cada lección muestra el código comentado en su propio idioma.

## ¿Qué es Rust?

Rust es un lenguaje de propósito general que permite crear programas nativos, desde herramientas de terminal y servicios hasta software de sistemas. Combina tipos estáticos con ownership (propiedad de los datos) y borrowing (préstamos): el compilador comprueba quién puede usar o modificar un valor. No requiere un recolector de basura para administrar memoria. [Introducción oficial](https://www.rust-lang.org/), [ownership](https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html).

Compilar significa transformar el código antes de ejecutarlo. En este repositorio, Cargo invoca el compilador y ejecuta los ejemplos. Rust también puede apuntar a WebAssembly; eso no significa que sus programas tengan acceso directo al DOM del navegador como JavaScript.

## Rust frente a otros lenguajes

Esta tabla describe los modelos habituales; las implementaciones y herramientas pueden variar.

| Lenguaje | Tipos y ejecución | Memoria y diferencia al pasar a Rust |
| --- | --- | --- |
| **Rust** | Tipos estáticos con inferencia; normalmente compila a código nativo. | Ownership, préstamos y liberación de recursos al terminar su vida útil; sin GC obligatorio. El compilador revisa restricciones sobre referencias. |
| **JavaScript (JS)** | Tipos dinámicos; lo ejecuta un motor, por ejemplo en el navegador o Node.js, que puede usar JIT. | Recolección de basura. En Rust debes precisar tipos compatibles y pensar en propiedad y préstamos; no basta con trasladar la sintaxis. |
| **TypeScript (TS)** | Agrega comprobación estática al ecosistema de JS; normalmente se transforma en JavaScript y sus tipos se borran. | Conserva el modelo de ejecución y memoria de JS. Una interfaz TS no valida datos externos al ejecutar; en Rust también debes validar entradas y reglas del negocio. |
| **Java** | Tipos estáticos; habitualmente compila a bytecode que ejecuta la JVM, con interpretación/JIT. | Usa GC para objetos. Rust no organiza todo mediante clases: usa structs, enums, métodos y traits, sin herencia de clases. |
| **C / C++** | Tipos estáticos y compilación nativa habitual. | C suele requerir gestión manual; C++ ofrece RAII y punteros inteligentes. Rust añade comprobaciones de préstamos en compilación para evitar muchos errores de memoria en código seguro. |
| **Python** | Tipado dinámico; ejecución habitual mediante un intérprete. Las anotaciones no son verificaciones automáticas en ejecución. | Gestión automática de memoria. Frente a scripts breves, Rust exige más decisiones explícitas y compilación, a cambio de control y comprobaciones estáticas. |

Fuentes: [JS y su ejecución](https://developer.mozilla.org/en-US/docs/Web/JavaScript), [tipos borrados de TS](https://www.typescriptlang.org/docs/handbook/2/basic-types.html), [JVM](https://dev.java/learn/jvm/), [GC de Java](https://dev.java/learn/jvm/tool/garbage-collection/java-specifics/), [Python](https://docs.python.org/3/tutorial/), [ownership y otros enfoques](https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html).

Si vienes de JS/TS, `let` de Rust es inmutable salvo que agregues `mut`; no se comporta como `let` de JavaScript. Si vienes de Java, un `struct` no es una clase con herencia. En Rust, `Option<T>` expresa ausencia y `Result<T, E>` expresa un resultado que puede fallar; el flujo normal puede tratar ambos con `match` en lugar de depender de excepciones.

## Ventajas de Rust y qué implican

- **Seguridad de memoria sin GC obligatorio:** ownership y préstamos detectan muchos usos de referencias inválidas durante la compilación. Los recursos se liberan al finalizar su vida útil; eso también ocurre al ejecutar, no significa que toda la memoria se gestione durante la compilación. [Ownership](https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html).
- **Rendimiento y control:** compilación nativa y abstracciones que permiten escribir código de alto nivel con poco coste adicional. El rendimiento real depende del algoritmo y la carga: este ejercicio de áreas no es un benchmark entre lenguajes. [Rust](https://www.rust-lang.org/).
- **Concurrencia más segura:** el sistema de tipos y propiedad ayuda a impedir data races en código seguro. No elimina bloqueos mutuos ni todos los problemas de orden de ejecución. [Concurrencia](https://doc.rust-lang.org/book/ch16-00-concurrency.html), [data races y otras carreras](https://doc.rust-lang.org/nomicon/races.html).
- **Modelos explícitos:** enums, `Option` y `Result` ayudan a describir estados y errores; `match` comprueba que se cubran las variantes. Practicamos estas herramientas en las lecciones 08–10.
- **Herramientas integradas:** Cargo, rustfmt, Clippy y el sistema de pruebas ofrecen un flujo común para compilar, mantener formato y verificar ejemplos, como muestra este repositorio.

Aprender Rust requiere tiempo: ownership, lifetimes y errores de compilación pueden resultar nuevos. La compilación y el ecosistema de cada dominio también influyen. Para interfaces web JS/TS sigue ofreciendo integración directa con el navegador; Java y Python tienen sus propias fortalezas. Elegir Rust depende del proyecto, el equipo y los requisitos; no implica que siempre sea más rápido o más adecuado.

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
| 17 | [Ejercicio: áreas de figuras](docs/es/17_areas.md) | [17_areas.rs](examples/17_areas.rs) |

## Ejercicio práctico: áreas

Selecciona **1: cuadrado, 2: triángulo, 3: círculo o 4: rectángulo** en un menú de terminal e ingresa sus medidas. Valida números finitos y estrictamente positivos, repite entradas inválidas y calcula el área con `f64` y π. La [guía paso a paso](docs/es/17_areas.md) incluye fórmulas, resultados esperados y retos.

```sh
cargo run --example 17_areas
cargo test --example 17_areas
```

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
