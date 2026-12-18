# 12. Traits y genéricos

[Español](../es/12_traits_generics.md) · [English](../en/12_traits_generics.md)

[¿Primera vez con Rust? Lee la lección 00](00_start_here.md). Los comentarios del ejemplo explican las instrucciones y los símbolos al usarlos.

## Qué aprenderás

Un trait define comportamiento compartido. Los genéricos permiten reutilizar código entre tipos. Un límite como `T: Summary` exige ese comportamiento al compilar.

## Paso a paso

1. Abre el [ejemplo](../../examples/12_traits_generics.rs) y lee las operaciones de arriba abajo.
2. Antes de ejecutarlo, predice la salida y explica cada `assert`.
3. Ejecuta el comando y compara el resultado con tu predicción.
4. Modifica el ejemplo con el ejercicio y vuelve a ejecutarlo.

```sh
cargo run --example 12_traits_generics
```

```rust
// Un trait declara un comportamiento que distintos tipos pueden implementar.
trait Summary {
    // Esta firma exige un método de lectura que devuelva String; ; indica que aquí no hay cuerpo por defecto.
    fn summary(&self) -> String;
}
// Este tipo de datos tendrá una implementación del trait Summary.
struct Lesson {
    // Este campo posee su texto; la coma separa campos y puede aparecer también al final.
    title: String,
}
// Implementamos el contrato Summary para Lesson; el método debe cumplir la firma del trait.
impl Summary for Lesson {
    // &self solo presta para lectura; el resultado es un String nuevo que el llamador poseerá.
    fn summary(&self) -> String {
        // Construye el texto que describe esta lección sin mover el título de self.
        format!("Lesson: {}", self.title)
    }
}
// <T: Summary> declara un tipo genérico con un límite; acepta una referencia a cualquier T que implemente Summary.
fn display<T: Summary>(item: &T) {
    // println! es una macro: ! distingue su llamada de una función. Imprime una línea; {} formatea valores, {nombre} captura un enlace y {:?} usa Debug.
    println!("{}", item.summary());
}
// fn declara una función; main es el punto de entrada; () indica que no recibe parámetros; { abre su cuerpo.
fn main() {
    // Instanciamos el struct por nombre; cada campo debe recibir un valor válido.
    let lesson = Lesson {
        // El literal &str se convierte en un String propio para el campo title.
        title: "Traits".to_owned(),
    };
    // assert_eq! compara los dos argumentos; si difieren, provoca panic. Aquí documenta y comprueba el resultado esperado al ejecutar main.
    assert_eq!(lesson.summary(), "Lesson: Traits");
    // Rust infiere T = Lesson; & presta la lección para evitar moverla.
    display(&lesson);
}
```

## Practica

Implementa `Summary` para un segundo tipo.

Explica con tus palabras qué cambió y qué mensaje del compilador te ayudó. No hace falta resolverlo a la primera.

[← Índice](../../README.md) · [Siguiente →](13_iterators_closures.md)
