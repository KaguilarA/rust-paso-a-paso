# 11. Colecciones

[Español](../es/11_collections.md) · [English](../en/11_collections.md)

## Qué aprenderás

`Vec<T>` almacena una secuencia que puede crecer. `HashMap<K, V>` asocia claves y valores. `get` devuelve `Option`, y `entry` permite insertar o actualizar una entrada.

## Paso a paso

1. Abre el [ejemplo](../../examples/11_collections.rs) y lee las operaciones de arriba abajo.
2. Antes de ejecutarlo, predice la salida y explica cada `assert`.
3. Ejecuta el comando y compara el resultado con tu predicción.
4. Modifica el ejemplo con el ejercicio y vuelve a ejecutarlo.

```sh
cargo run --example 11_collections
```

```rust
use std::collections::HashMap;
fn main() {
    let mut topics = vec!["variables", "functions"];
    topics.push("ownership");
    let mut counts = HashMap::new();
    for topic in &topics {
        *counts.entry(*topic).or_insert(0) += 1;
    }
    assert_eq!(counts.get("ownership"), Some(&1));
    println!("{topics:?}");
}
```

## Practica

Cuenta cuántas veces aparece cada palabra de una lista.

Explica con tus palabras qué cambió y qué mensaje del compilador te ayudó. No hace falta resolverlo a la primera.

[← Índice](../../README.md) · [Siguiente →](12_traits_generics.md)
