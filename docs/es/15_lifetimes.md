# 15. Lifetimes de referencias

[Español](../es/15_lifetimes.md) · [English](../en/15_lifetimes.md)

[¿Primera vez con Rust? Lee la lección 00](00_start_here.md). Los comentarios del ejemplo explican las instrucciones y los símbolos al usarlos.

## Qué aprenderás

Los lifetimes describen relaciones entre referencias; no alargan la vida de un valor. Aquí el resultado solo puede usarse mientras ambos préstamos de entrada sigan siendo válidos. El compilador suele inferir lifetimes, pero esta firma necesita anotaciones.

## Paso a paso

1. Abre el [ejemplo](../../examples/15_lifetimes.rs) y lee las operaciones de arriba abajo.
2. Antes de ejecutarlo, predice la salida y explica cada `assert`.
3. Ejecuta el comando y compara el resultado con tu predicción.
4. Modifica el ejemplo con el ejercicio y vuelve a ejecutarlo.

```sh
cargo run --example 15_lifetimes
```

```rust
// <'a> declara un lifetime; vincula la referencia devuelta a un periodo válido para ambas entradas, sin prolongarlas.
fn longer<'a>(left: &'a str, right: &'a str) -> &'a str {
    // Comparamos longitudes en bytes; >= incluye el caso de igualdad.
    if left.len() >= right.len() {
        // Devuelve la referencia izquierda sin copiar el texto ni tomar su propiedad.
        left
    // else elige la alternativa cuando la condición anterior es falsa.
    } else {
        // Devuelve la otra referencia; ambas ramas deben cumplir el lifetime de la firma.
        right
    }
}
// fn declara una función; main es el punto de entrada; () indica que no recibe parámetros; { abre su cuerpo.
fn main() {
    // El primer String vive en este bloque main y conserva su propiedad.
    let first = String::from("Rust");
    // El segundo String también vive hasta el final de este bloque.
    let second = String::from("ownership");
    // Prestamos ambos valores; result solo puede usarse mientras los préstamos sigan siendo válidos.
    let result = longer(&first, &second);
    // assert_eq! compara los dos argumentos; si difieren, provoca panic. Aquí documenta y comprueba el resultado esperado al ejecutar main.
    assert_eq!(result, "ownership");
    // println! es una macro: ! distingue su llamada de una función. Imprime una línea; {} formatea valores, {nombre} captura un enlace y {:?} usa Debug.
    println!("{result}");
}
```

## Practica

Declara un String dentro de un bloque y observa por qué no puedes usar fuera una referencia que podría apuntarle.

Explica con tus palabras qué cambió y qué mensaje del compilador te ayudó. No hace falta resolverlo a la primera.

[← Índice](../../README.md) · [Siguiente →](16_testing.md)
