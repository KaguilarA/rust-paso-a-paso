# 06. Referencias y préstamos

[Español](_borrowing.md) · [English](_borrowing.en.md)

[¿Primera vez con Rust? Lee la lección 00](../../docs/es/00_start_here.md). Los comentarios del ejemplo explican las instrucciones y los símbolos al usarlos.

[Guía para ejecutar las lecciones](../../GUIA_EJECUCION.md)

## Qué enseña exactamente este archivo

Este archivo es una lección de Rust: cada operación del ejemplo corresponde a un objetivo observable.

| Sintaxis o bloque | Lo que debes poder explicar o demostrar |
| --- | --- |
| `text: &str` | Prestar texto para leer sin transferir propiedad. |
| `-> usize; len()` | Devolver la longitud en bytes. |
| `text: &mut String` | Prestar acceso exclusivo para modificar el texto. |
| `&text; &mut text` | Seguir préstamos sucesivos y observar Rust! al finalizar. |

Para enseñar: pide que se lea el código en orden, se prediga su resultado y se explique el ejercicio sin copiar los comentarios. El código fuente y esta guía forman una sola lección.

## Qué aprenderás

`&T` permite leer sin tomar propiedad. `&mut T` permite modificar. Mientras una referencia mutable está activa, no puedes tener otras referencias al mismo valor. Los préstamos terminan tras su último uso.

## Paso a paso

1. Abre el [ejemplo](_borrowing.rs) y lee las operaciones de arriba abajo.
2. Antes de ejecutarlo, predice la salida y explica cada `assert`.
3. Ejecuta el comando y compara el resultado con tu predicción.
4. Modifica el ejemplo con el ejercicio y vuelve a ejecutarlo.

```sh
cargo run --example leccion6_borrowing
```

```rust
// &str presta una vista de texto; usize es el entero sin signo usado para longitudes e índices.
fn byte_length(text: &str) -> usize {
    // Devuelve bytes sin tomar propiedad del texto; aquí la falta de ; devuelve el resultado.
    text.len()
}

// &mut presta acceso exclusivo para modificar el String. Sin ->, la función devuelve ().
fn append_mark(text: &mut String) {
    // push agrega un char al String prestado; no reemplaza a su propietario.
    text.push('!');
}

// fn declara una función; main es el punto de entrada; () indica que no recibe parámetros; { abre su cuerpo.
fn main() {
    // El propietario debe declarar mut para permitir después un préstamo mutable.
    let mut text = String::from("Rust");

    // &text presta el String; Rust adapta &String a &str. Tras la llamada podemos volver a usar text.
    assert_eq!(byte_length(&text), 4);

    // &mut text crea el préstamo exclusivo durante la llamada; el String original acaba en Rust!.
    append_mark(&mut text);

    // println! es una macro: ! distingue su llamada de una función. Imprime una línea; {} formatea valores, {nombre} captura un enlace y {:?} usa Debug.
    println!("{text}");
}
```

## Practica

Agrega una función que reciba `&str` y cuente sus caracteres con `chars().count()`.

Explica con tus palabras qué cambió y qué mensaje del compilador te ayudó. No hace falta resolverlo a la primera.

[← Índice](../../README.md) · [Siguiente →](../leccion7_strings_slices/_strings_slices.md)
