# 13. Iteradores y closures

[Español](_iterators_closures.md) · [English](_iterators_closures.en.md)

[¿Primera vez con Rust? Lee la lección 00](../../docs/es/00_start_here.md). Los comentarios del ejemplo explican las instrucciones y los símbolos al usarlos.

[Guía para ejecutar las lecciones](../../GUIA_EJECUCION.md)

## Qué enseña exactamente este archivo

Este archivo es una lección de Rust: cada operación del ejemplo corresponde a un objetivo observable.

| Sintaxis o bloque | Lo que debes poder explicar o demostrar |
| --- | --- |
| `iter(); copied()` | Pasar de referencias a enteros copiables sin consumir el array. |
| `filter; % 2 == 0` | Seleccionar números pares mediante un predicado. |
| `map; factor` | Transformar valores con una closure que captura su entorno. |
| `let result: Vec<i32>; collect()` | Explicar evaluación perezosa y obtener [6, 12]. |

Para enseñar: pide que se lea el código en orden, se prediga su resultado y se explique el ejercicio sin copiar los comentarios. El código fuente y esta guía forman una sola lección.

## Qué aprenderás

Una closure es una función anónima que puede capturar su entorno. Los adaptadores de iteradores como `filter` y `map` son perezosos: un consumidor como `collect` o `sum` realiza el trabajo.

## Paso a paso

1. Abre el [ejemplo](_iterators_closures.rs) y lee las operaciones de arriba abajo.
2. Antes de ejecutarlo, predice la salida y explica cada `assert`.
3. Ejecuta el comando y compara el resultado con tu predicción.
4. Modifica el ejemplo con el ejercicio y vuelve a ejecutarlo.

```sh
cargo run --example leccion13_iterators_closures
```

```rust
// fn declara una función; main es el punto de entrada; () indica que no recibe parámetros; { abre su cuerpo.
fn main() {
    // Este array es la fuente de valores de la cadena de iteradores.
    let numbers = [1, 2, 3, 4, 5];
    // La closure de map capturará factor mediante un préstamo compartido.
    let factor = 3;
    // La anotación indica a collect qué colección construir al final de la cadena.
    let result: Vec<i32> = numbers
        // iter crea un iterador de referencias &i32; aún no recorre todo el array.
        .iter()
        // copied transforma cada &i32 en i32 porque i32 implementa Copy.
        .copied()
        // |number| declara una closure; % calcula el resto; filter conserva los pares. Su predicado recibe &i32.
        .filter(|number| number % 2 == 0)
        // map transforma cada i32 usando la closure y el factor capturado del entorno.
        .map(|number| number * factor)
        // collect consume el iterador: ahora se ejecutan filter y map y se construye el Vec.
        .collect();

    // assert_eq! compara los dos argumentos; si difieren, provoca panic. Aquí documenta y comprueba el resultado esperado al ejecutar main.
    assert_eq!(result, vec![6, 12]);

    // println! es una macro: ! distingue su llamada de una función. Imprime una línea; {} formatea valores, {nombre} captura un enlace y {:?} usa Debug.
    println!("{result:?}");
}
```

## Practica

Filtra números mayores que un umbral capturado por una closure.

Explica con tus palabras qué cambió y qué mensaje del compilador te ayudó. No hace falta resolverlo a la primera.

[← Índice](../../README.md) · [Siguiente →](../leccion14_modules/_modules.md)
