# 01. Variables y mutabilidad

[Español](_variables.md) · [English](_variables.en.md)

[¿Primera vez con Rust? Lee la lección 00](../../docs/es/00_start_here.md). Los comentarios del ejemplo explican las instrucciones y los símbolos al usarlos.

[Guía para ejecutar las lecciones](../../GUIA_EJECUCION.md)

## Qué enseña exactamente este archivo

Este archivo es una lección de Rust: cada operación del ejemplo corresponde a un objetivo observable.

| Sintaxis o bloque | Lo que debes poder explicar o demostrar |
| --- | --- |
| `const LIMIT: u32` | Distinguir una constante de un enlace local y leer la anotación u32. |
| `let mut count; +=` | Explicar por qué count puede cambiar y demostrar el error al quitar mut. |
| `let label = label.len()` | Identificar shadowing y el cambio de &str a usize. |
| `assert_eq!; println!` | Comprobar count = 2 e imprimir valores con interpolación. |

Para enseñar: pide que se lea el código en orden, se prediga su resultado y se explique el ejercicio sin copiar los comentarios. El código fuente y esta guía forman una sola lección.

## Qué aprenderás

Declara con `let`. Los enlaces son inmutables salvo que uses `mut`. Shadowing crea un enlace nuevo, incluso de otro tipo. Una constante requiere un tipo explícito.

## Paso a paso

1. Abre el [ejemplo](_variables.rs) y lee las operaciones de arriba abajo.
2. Antes de ejecutarlo, predice la salida y explica cada `assert`.
3. Ejecuta el comando y compara el resultado con tu predicción.
4. Modifica el ejemplo con el ejercicio y vuelve a ejecutarlo.

```sh
cargo run --example leccion1_variables
```

```rust
// const define una constante; : u32 exige un entero sin signo de 32 bits; = asigna el valor; ; termina la declaración.
const LIMIT: u32 = 10;

// fn declara una función; main es el punto de entrada; () indica que no recibe parámetros; { abre su cuerpo.
fn main() {
    // let crea un enlace; mut permite reasignarlo. Aquí Rust infiere i32 para el entero.
    let mut count = 1;
    // += suma y guarda el resultado: equivale a count = count + 1.
    count += 1;

    // Las comillas dobles crean un literal de texto de tipo &str; label es inmutable.
    let label = "Rust";

    // Shadowing: un nuevo let oculta el enlace anterior; ahora label es usize y contiene la longitud en bytes.
    let label = label.len();

    // assert_eq! compara los dos argumentos; si difieren, provoca panic. Aquí documenta y comprueba el resultado esperado al ejecutar main.
    assert_eq!(count, 2);

    // println! es una macro: ! distingue su llamada de una función. Imprime una línea; {} formatea valores, {nombre} captura un enlace y {:?} usa Debug.
    println!("count={count}, length={label}, limit={LIMIT}");
}
```

## Practica

Cambia el contador y convierte un texto en su longitud usando shadowing.

Explica con tus palabras qué cambió y qué mensaje del compilador te ayudó. No hace falta resolverlo a la primera.

[← Índice](../../README.md) · [Siguiente →](../leccion2_types/_types.md)
