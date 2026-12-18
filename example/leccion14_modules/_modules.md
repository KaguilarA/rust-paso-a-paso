# 14. Módulos y visibilidad

[Español](_modules.md) · [English](_modules.en.md)

[¿Primera vez con Rust? Lee la lección 00](../../docs/es/00_start_here.md). Los comentarios del ejemplo explican las instrucciones y los símbolos al usarlos.

[Guía para ejecutar las lecciones](../../GUIA_EJECUCION.md)

## Qué enseña exactamente este archivo

Este archivo es una lección de Rust: cada operación del ejemplo corresponde a un objetivo observable.

| Sintaxis o bloque | Lo que debes poder explicar o demostrar |
| --- | --- |
| `mod learning` | Crear un espacio de nombres. |
| `pub fn greeting` | Exponer una función al módulo padre. |
| `fn prefix` | Mantener privado un detalle de implementación. |
| `use; ::; &'static str` | Importar una función y reconocer un literal con referencia estática. |

Para enseñar: pide que se lea el código en orden, se prediga su resultado y se explique el ejercicio sin copiar los comentarios. El código fuente y esta guía forman una sola lección.

## Qué aprenderás

`mod` organiza código. Los elementos son privados por defecto; `pub` expone una API. `use` trae nombres al ámbito. Un módulo también puede vivir en otro archivo, por ejemplo `src/tasks.rs`.

## Paso a paso

1. Abre el [ejemplo](_modules.rs) y lee las operaciones de arriba abajo.
2. Antes de ejecutarlo, predice la salida y explica cada `assert`.
3. Ejecuta el comando y compara el resultado con tu predicción.
4. Modifica el ejemplo con el ejercicio y vuelve a ejecutarlo.

```sh
cargo run --example leccion14_modules
```

```rust
// mod crea un espacio de nombres; sus elementos son privados por defecto.
mod learning {
    // pub permite llamar a greeting desde el módulo padre; name es texto prestado.
    pub fn greeting(name: &str) -> String {
        // La función pública puede usar prefix, que es privada dentro del mismo módulo.
        format!("{} {name}", prefix())
    }
    // 'static indica que la referencia devuelta es válida durante todo el programa, como este literal.
    fn prefix() -> &'static str {
        // El literal de texto puede devolverse prestado; no hace falta crear un String.
        "Hello / Hola"
    }
}

// Importamos greeting para poder llamarla sin escribir learning:: cada vez.
use learning::greeting;

// fn declara una función; main es el punto de entrada; () indica que no recibe parámetros; { abre su cuerpo.
fn main() {
    // assert_eq! compara los dos argumentos; si difieren, provoca panic. Aquí documenta y comprueba el resultado esperado al ejecutar main.
    assert_eq!(greeting("Rust"), "Hello / Hola Rust");

    // println! es una macro: ! distingue su llamada de una función. Imprime una línea; {} formatea valores, {nombre} captura un enlace y {:?} usa Debug.
    println!("{}", greeting("Rust"));
}
```

## Practica

Mueve el módulo a un archivo aparte dentro de un proyecto creado con `cargo new`.

Explica con tus palabras qué cambió y qué mensaje del compilador te ayudó. No hace falta resolverlo a la primera.

[← Índice](../../README.md) · [Siguiente →](../leccion15_lifetimes/_lifetimes.md)
