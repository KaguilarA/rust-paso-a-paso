# 04. Condiciones y bucles

[Español](_control_flow.md) · [English](_control_flow.en.md)

[¿Primera vez con Rust? Lee la lección 00](../../docs/es/00_start_here.md). Los comentarios del ejemplo explican las instrucciones y los símbolos al usarlos.

[Guía para ejecutar las lecciones](../../GUIA_EJECUCION.md)

## Qué enseña exactamente este archivo

Este archivo es una lección de Rust: cada operación del ejemplo corresponde a un objetivo observable.

| Sintaxis o bloque | Lo que debes poder explicar o demostrar |
| --- | --- |
| `for; 1..=5` | Recorrer un rango inclusivo y acumular 15. |
| `if ... else` | Usar una condición booleana para producir un valor. |
| `while; -=` | Explicar la condición de salida y evitar un bucle infinito. |
| `loop; break` | Devolver 30 desde un loop usando break con un valor. |

Para enseñar: pide que se lea el código en orden, se prediga su resultado y se explique el ejercicio sin copiar los comentarios. El código fuente y esta guía forman una sola lección.

## Qué aprenderás

`if` requiere un booleano y puede devolver un valor. `for` recorre iterables. `while` repite mientras se cumple una condición. `loop` continúa hasta `break`.

## Paso a paso

1. Abre el [ejemplo](_control_flow.rs) y lee las operaciones de arriba abajo.
2. Antes de ejecutarlo, predice la salida y explica cada `assert`.
3. Ejecuta el comando y compara el resultado con tu predicción.
4. Modifica el ejemplo con el ejercicio y vuelve a ejecutarlo.

```sh
cargo run --example leccion4_control_flow
```

```rust
// fn declara una función; main es el punto de entrada; () indica que no recibe parámetros; { abre su cuerpo.
fn main() {
    // Acumulador mutable: irá guardando la suma durante el recorrido.
    let mut sum = 0;

    // for recorre cada valor del rango; ..= incluye el extremo 5, mientras que .. lo excluiría.
    for number in 1..=5 {
        // En cada vuelta agregamos el valor actual al acumulador; al terminar será 15.
        sum += number;
    }

    // if es una expresión; ambas ramas devuelven &str. > compara y produce un bool.
    let label = if sum > 10 { "large" } else { "small" };
    // Este contador debe poder cambiar para que la condición de while llegue a ser falsa.
    let mut remaining = 2;

    // while vuelve a evaluar el bool antes de cada vuelta; con cero deja de entrar.
    while remaining > 0 {
        // -= resta y reasigna; sin este avance el bucle no terminaría.
        remaining -= 1;
    }

    // Contamos vueltas para mostrar un loop que termina mediante break.
    let mut attempts = 0;

    // loop repite sin condición propia; su valor será el que entreguemos a break.
    let answer = loop {
        // Avanzamos una vuelta antes de comprobar la condición de salida.
        attempts += 1;
        // == compara igualdad; = asigna. Esta rama se ejecuta en la segunda vuelta.
        if attempts == 2 {
            // break sale del loop y entrega 15 * 2 como valor de la expresión loop.
            break sum * attempts;
        }
    };

    // assert_eq! compara los dos argumentos; si difieren, provoca panic. Aquí documenta y comprueba el resultado esperado al ejecutar main.
    assert_eq!(answer, 30);

    // println! es una macro: ! distingue su llamada de una función. Imprime una línea; {} formatea valores, {nombre} captura un enlace y {:?} usa Debug.
    println!("{sum}: {label}, remaining={remaining}");
}
```

## Practica

Suma solo los números pares del 1 al 10.

Explica con tus palabras qué cambió y qué mensaje del compilador te ayudó. No hace falta resolverlo a la primera.

[← Índice](../../README.md) · [Siguiente →](../leccion5_ownership/_ownership.md)
