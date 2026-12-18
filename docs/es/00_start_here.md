# 00. Rust desde cero: cómo leer y ejecutar código

[Español](00_start_here.md) · [English](../en/00_start_here.md)

## Qué es Rust

Rust es un lenguaje de programación compilado: escribes código en archivos `.rs` y el compilador lo transforma en un programa ejecutable para una plataforma. Antes de ejecutarlo, comprueba tipos y reglas de acceso a los datos. Si encuentra un error, debes corregirlo antes de generar el ejecutable.

Una variable da un nombre a un valor. Un tipo define qué valores y operaciones son válidos. Una función agrupa instrucciones y puede devolver un resultado. No necesitas dominar estos conceptos antes de empezar: los practicarás uno por uno.

## Las herramientas

- **rustup** instala y administra versiones de las herramientas de Rust.
- **rustc** es el compilador.
- **Cargo** administra proyectos, compilación, dependencias, ejemplos y pruebas.
- **rustfmt** da formato al código mediante `cargo fmt`.
- **Clippy** detecta problemas y sugiere mejoras mediante `cargo clippy`.

Instala Rust desde [rustup](https://rustup.rs/), abre una terminal y entra en la carpeta del repositorio:

```powershell
# Cambia de carpeta; este comando es de PowerShell, no de Rust.
cd C:\Users\kevin\Repositories\rust-paso-a-paso
# Comprueba que las herramientas están disponibles.
rustc --version
cargo --version
# Compila y ejecuta solo la primera lección.
cargo run --example leccion1_variables
```

`--example` selecciona un archivo de `example/` por el nombre registrado en `Cargo.toml`. Cada ejemplo tiene su propio `main`: son programas independientes. Este repositorio no tiene un programa predeterminado para `cargo run` sin argumentos.

## Tu primer programa, símbolo por símbolo

```rust
// Un comentario explica el código; no es una instrucción ejecutable.
fn main() {
    // let crea un enlace entre un nombre y un valor.
    let greeting = "Hola, Rust";
    // ! indica una macro; {greeting} inserta el valor y println! agrega un salto de línea.
    println!("{greeting}");
} // La llave cierra el cuerpo de main.
```

`fn` significa función; `main` es el nombre que Rust busca para comenzar este ejecutable. Los paréntesis `()` contienen los parámetros; aquí están vacíos. Las llaves `{}` agrupan el cuerpo. El punto y coma `;` termina una instrucción. Las comillas dobles delimitan texto. La indentación facilita la lectura; las llaves determinan los bloques.

## Diccionario de sintaxis

| Símbolo | Cómo leerlo | Ejemplo |
| --- | --- | --- |
| `//`, `/* ... */` | Comentario de línea o de bloque | `// explicación` |
| `///`, `//!` | Documentación de un elemento o del módulo contenedor | `//! Guía del módulo` |
| `let`, `mut` | Crear un enlace; permitir que cambie | `let mut count = 0;` |
| `:`, `->` | Tipo de un parámetro/campo/enlace; tipo de retorno | `fn size(x: i32) -> i32` |
| `=`, `==` | Asignar; comparar igualdad | `count = 2;`, `count == 2` |
| `()`, `{}`, `[]` | Argumentos o tuplas; bloques; arrays o índices, según el contexto | `add(1, 2)`, `[1, 2]` |
| `;` | Terminar una instrucción y descartar su valor de expresión | `let x = 1;` |
| `.`, `::` | Acceder a un campo/método; recorrer una ruta o función asociada | `text.len()`, `String::from("hi")` |
| `&`, `&mut`, `*` | Prestar, prestar con acceso exclusivo, desreferenciar; `*` también multiplica según contexto | `&text`, `&mut text`, `*counter += 1` |
| `!` | Macro después de un nombre; negación antes de un booleano | `println!("hi")`, `!ready` |
| `<T>`, `::<T>` | Parámetro de tipo; argumento de tipo explícito en una expresión | `Vec<i32>`, `parse::<u16>()` |
| `=>`, `?` | Rama de match; propagación temprana de un error en Result | `Ok(x) => x`, `parse()?` |
| `..`, `..=` | Rango sin incluir o incluyendo el extremo final | `0..3`, `1..=3` |
| `\|value\|` | Parámetro de una closure, una función anónima | `\|x\| x + 1` |
| `'a` | Nombre de un lifetime, no un carácter entre comillas | `&'a str` |

Los símbolos dependen del contexto: `{}` dentro de un texto de formato no abre un bloque del programa. Aprende a leer primero las palabras y después los delimitadores.

## Instrucciones, expresiones y alcance

Una expresión produce un valor, como `2 + 3`. Una instrucción como `let total = 2 + 3;` realiza una acción. Un bloque puede devolver su última expresión si no termina con `;`; esto explica por qué verás funciones sin `return`. `()` también es el tipo unidad: representa ausencia de un resultado útil.

Un enlace local está disponible dentro de su alcance, normalmente desde su declaración hasta el final del bloque. Al salir del alcance se liberan los recursos de los valores que posee, salvo que su propiedad se haya movido. Ownership y préstamos se estudian después con ejemplos propios.

## Leer un error sin perderse

1. Lee el primer error y su ubicación `archivo:línea:columna`.
2. Mira el fragmento subrayado y los tipos esperados/encontrados.
3. Lee los mensajes `help` y `note`; son pistas, no cambios que debas aceptar sin entender.
4. Corrige una causa y vuelve a ejecutar `cargo check --all-targets`.
5. Si aparece un código como E0382, consulta `rustc --explain E0382`.

Prueba quitar `mut` de la primera lección y observa por qué falla la reasignación. Restaura `mut` después. Un error de compilación sucede antes de ejecutar; un `panic` sucede al ejecutar, por ejemplo si un `assert!` no se cumple.

## Qué archivo cumple cada función

- `Cargo.toml`: nombre, edición y configuración del paquete; es TOML, no Rust.
- `Cargo.lock`: versiones resueltas por Cargo; es generado, no se edita como una lección.
- `rust-toolchain.toml`: selecciona el canal y las herramientas del proyecto.
- `src/lib.rs`: raíz de la biblioteca; aquí orienta hacia los ejemplos.
- `example/leccionN_tema/_tema.rs`: programas independientes, con comentarios en ambos idiomas.
- `example/leccionN_tema/_tema.md` y `_<tema>.en.md`: guías en español e inglés junto al código; `docs/` conserva la introducción y la bitácora.
- `.github/workflows/ci.yml`: comprobaciones que GitHub ejecuta; es YAML.
- `target/`: resultados de compilación; Git lo ignora.

## Cómo enseñar con este repositorio

Lee la firma o declaración en voz alta. Explica el tipo y quién posee o presta cada dato cuando ese concepto aparezca. Predice el resultado antes de ejecutar. Cambia una sola cosa y usa el compilador para comprobar tu explicación. Las líneas ES y EN explican la misma operación: no son dos instrucciones diferentes.

[Índice](../../README.md) · [Primera lección →](../../example/leccion1_variables/_variables.md)
