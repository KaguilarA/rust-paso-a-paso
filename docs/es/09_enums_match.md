# 09. Enums y pattern matching

[Español](../es/09_enums_match.md) · [English](../en/09_enums_match.md)

## Qué aprenderás

Un `enum` expresa alternativas y cada variante puede contener datos diferentes. `match` debe cubrir todas las posibilidades. Este modelo evita estados que no tienen sentido.

## Paso a paso

1. Abre el [ejemplo](../../examples/09_enums_match.rs) y lee las operaciones de arriba abajo.
2. Antes de ejecutarlo, predice la salida y explica cada `assert`.
3. Ejecuta el comando y compara el resultado con tu predicción.
4. Modifica el ejemplo con el ejercicio y vuelve a ejecutarlo.

```sh
cargo run --example 09_enums_match
```

```rust
enum Status {
    Pending,
    InProgress(u8),
    Done,
}
fn describe(status: Status) -> String {
    match status {
        Status::Pending => "pending".to_owned(),
        Status::InProgress(percent) => format!("{percent}%"),
        Status::Done => "done".to_owned(),
    }
}
fn main() {
    assert_eq!(describe(Status::Pending), "pending");
    assert_eq!(describe(Status::Done), "done");
    println!("{}", describe(Status::InProgress(50)));
}
```

## Practica

Agrega una variante `Cancelled` y actualiza el match.

Explica con tus palabras qué cambió y qué mensaje del compilador te ayudó. No hace falta resolverlo a la primera.

[← Índice](../../README.md) · [Siguiente →](10_option_result.md)
