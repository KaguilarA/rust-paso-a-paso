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

[Guía para ejecutar cada lección](GUIA_EJECUCION.md). Cada carpeta `example/leccionN_tema/` reúne `_tema.rs`, `_tema.md` y `_tema.en.md`; la guía de cada lección detalla los objetivos que estamos enseñando.

## Cómo empezar

Instala Rust con [rustup](https://rustup.rs/). Desde la raíz del repositorio:

```sh
cargo run --example leccion1_variables
cargo check --all-targets
cargo test --all-targets
```

Sigue las lecciones en orden. Lee, predice la salida, ejecuta, cambia algo y explica el resultado. Los `assert` de cada `main` se ejecutan con `cargo run`; `cargo test` ejecuta las pruebas marcadas con `#[test]`.

## Ruta de aprendizaje

| Paso | Tema | Ejemplo |
| --- | --- | --- |
| 01 | [Variables y mutabilidad](example/leccion1_variables/_variables.md) | [_variables.rs](example/leccion1_variables/_variables.rs) |
| 02 | [Tipos de datos](example/leccion2_types/_types.md) | [_types.rs](example/leccion2_types/_types.rs) |
| 03 | [Funciones y expresiones](example/leccion3_functions/_functions.md) | [_functions.rs](example/leccion3_functions/_functions.rs) |
| 04 | [Condiciones y bucles](example/leccion4_control_flow/_control_flow.md) | [_control_flow.rs](example/leccion4_control_flow/_control_flow.rs) |
| 05 | [Ownership y movimientos](example/leccion5_ownership/_ownership.md) | [_ownership.rs](example/leccion5_ownership/_ownership.rs) |
| 06 | [Referencias y préstamos](example/leccion6_borrowing/_borrowing.md) | [_borrowing.rs](example/leccion6_borrowing/_borrowing.rs) |
| 07 | [Strings y slices](example/leccion7_strings_slices/_strings_slices.md) | [_strings_slices.rs](example/leccion7_strings_slices/_strings_slices.rs) |
| 08 | [Modelos de datos: structs y métodos](example/leccion8_data_models/_data_models.md) | [_data_models.rs](example/leccion8_data_models/_data_models.rs) |
| 09 | [Enums y pattern matching](example/leccion9_enums_match/_enums_match.md) | [_enums_match.rs](example/leccion9_enums_match/_enums_match.rs) |
| 10 | [Ausencias y errores](example/leccion10_option_result/_option_result.md) | [_option_result.rs](example/leccion10_option_result/_option_result.rs) |
| 11 | [Colecciones](example/leccion11_collections/_collections.md) | [_collections.rs](example/leccion11_collections/_collections.rs) |
| 12 | [Traits y genéricos](example/leccion12_traits_generics/_traits_generics.md) | [_traits_generics.rs](example/leccion12_traits_generics/_traits_generics.rs) |
| 13 | [Iteradores y closures](example/leccion13_iterators_closures/_iterators_closures.md) | [_iterators_closures.rs](example/leccion13_iterators_closures/_iterators_closures.rs) |
| 14 | [Módulos y visibilidad](example/leccion14_modules/_modules.md) | [_modules.rs](example/leccion14_modules/_modules.rs) |
| 15 | [Lifetimes de referencias](example/leccion15_lifetimes/_lifetimes.md) | [_lifetimes.rs](example/leccion15_lifetimes/_lifetimes.rs) |
| 16 | [Pruebas unitarias](example/leccion16_testing/_testing.md) | [_testing.rs](example/leccion16_testing/_testing.rs) |
| 17 | [Ejercicio: áreas de figuras](example/leccion17_areas/_areas.md) | [_areas.rs](example/leccion17_areas/_areas.rs) |
| 18 | [OOP vs DOP](example/leccion18_oop_vs_dop/_oop_vs_dop.md) | [_oop_vs_dop.rs](example/leccion18_oop_vs_dop/_oop_vs_dop.rs) |
| 19 | [Memoria y Drop](example/leccion19_memory/_memory.md) | [_memory.rs](example/leccion19_memory/_memory.rs) |

## Ejercicio práctico: áreas

Selecciona **1: cuadrado, 2: triángulo, 3: círculo o 4: rectángulo** en un menú de terminal e ingresa sus medidas. Valida números finitos y estrictamente positivos, repite entradas inválidas y calcula el área con `f64` y π. La [guía paso a paso](example/leccion17_areas/_areas.md) incluye fórmulas, resultados esperados y retos.

```sh
cargo run --example leccion17_areas
cargo test --example leccion17_areas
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

## Orientación a objetos

[OOP vs DOP en Rust](example/leccion18_oop_vs_dop/_oop_vs_dop.md) explica encapsulación, polimorfismo y composición, con ejemplos y límites propios del lenguaje.

## Memoria y recursos

[Garbage collector y limpieza de memoria](MEMORIA.md) explica qué hace el runtime y qué debes liberar explícitamente.
