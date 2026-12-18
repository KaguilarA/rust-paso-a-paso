# 12. Traits y genéricos

[Español](../es/12_traits_generics.md) · [English](../en/12_traits_generics.md)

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
trait Summary {
    fn summary(&self) -> String;
}
struct Lesson {
    title: String,
}
impl Summary for Lesson {
    fn summary(&self) -> String {
        format!("Lesson: {}", self.title)
    }
}
fn display<T: Summary>(item: &T) {
    println!("{}", item.summary());
}
fn main() {
    let lesson = Lesson {
        title: "Traits".to_owned(),
    };
    assert_eq!(lesson.summary(), "Lesson: Traits");
    display(&lesson);
}
```

## Practica

Implementa `Summary` para un segundo tipo.

Explica con tus palabras qué cambió y qué mensaje del compilador te ayudó. No hace falta resolverlo a la primera.

[← Índice](../../README.md) · [Siguiente →](13_iterators_closures.md)
