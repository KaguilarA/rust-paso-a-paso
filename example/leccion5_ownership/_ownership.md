# 05. Ownership y movimientos

[Español](_ownership.md) · [English](_ownership.en.md)

[¿Primera vez con Rust? Lee la lección 00](../../docs/es/00_start_here.md). Los comentarios del ejemplo explican las instrucciones y los símbolos al usarlos.

[Guía para ejecutar las lecciones](../../GUIA_EJECUCION.md)

## Qué enseña exactamente este archivo

Este archivo es una lección de Rust: cada operación del ejemplo corresponde a un objetivo observable.

| Sintaxis o bloque | Lo que debes poder explicar o demostrar |
| --- | --- |
| `String::from` | Crear texto con propiedad. |
| `let moved = original` | Explicar el movimiento y reproducir E0382 al usar el enlace anterior. |
| `clone()` | Crear una copia independiente y reconocer su coste. |
| `let copied = number` | Comparar el movimiento de String con Copy de i32. |

Para enseñar: pide que se lea el código en orden, se prediga su resultado y se explique el ejercicio sin copiar los comentarios. El código fuente y esta guía forman una sola lección.

## Qué aprenderás

Cada valor tiene un propietario. Asignar un `String` a otro enlace mueve su propiedad; el enlace anterior deja de poder usarse. `clone` copia los datos explícitamente. Tipos como `i32` implementan `Copy`.

## Paso a paso

1. Abre el [ejemplo](_ownership.rs) y lee las operaciones de arriba abajo.
2. Antes de ejecutarlo, predice la salida y explica cada `assert`.
3. Ejecuta el comando y compara el resultado con tu predicción.
4. Modifica el ejemplo con el ejercicio y vuelve a ejecutarlo.

```sh
cargo run --example leccion5_ownership
```

```rust
// fn declara una función; main es el punto de entrada; () indica que no recibe parámetros; { abre su cuerpo.
fn main() {
    // String posee texto que puede crecer; :: accede a from, una función asociada que crea el valor.
    let original = String::from("Rust");
    // Se mueve la propiedad del String; original ya no puede usarse. El contenido no se clona.
    let moved = original;
    // println!("{original}"); // E0382: value moved / valor movido
    // . llama a un método; clone crea otra copia del texto con propiedad independiente.
    let cloned = moved.clone();
    // Este entero es i32 e implementa Copy, a diferencia de String.
    let number = 42;
    // Copy permite conservar ambos enlaces utilizables después de esta asignación.
    let copied = number;

    // assert_eq! compara los dos argumentos; si difieren, provoca panic. Aquí documenta y comprueba el resultado esperado al ejecutar main.
    assert_eq!(moved, cloned);

    // println! es una macro: ! distingue su llamada de una función. Imprime una línea; {} formatea valores, {nombre} captura un enlace y {:?} usa Debug.
    println!("{moved}, {cloned}, {number}, {copied}");
}
```

## Practica

Intenta imprimir `original` después del movimiento, lee el error y luego usa `clone` antes del movimiento.

Explica con tus palabras qué cambió y qué mensaje del compilador te ayudó. No hace falta resolverlo a la primera.

[← Índice](../../README.md) · [Siguiente →](../leccion6_borrowing/_borrowing.md)
