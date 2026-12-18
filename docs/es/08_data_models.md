# 08. Modelos de datos: structs y métodos

[Español](../es/08_data_models.md) · [English](../en/08_data_models.md)

## Qué aprenderás

Un `struct` agrupa campos con nombre. `impl` define comportamiento. `&self` presta la instancia y `&mut self` permite modificarla. `Self` representa el tipo del bloque.

## Paso a paso

1. Abre el [ejemplo](../../examples/08_data_models.rs) y lee las operaciones de arriba abajo.
2. Antes de ejecutarlo, predice la salida y explica cada `assert`.
3. Ejecuta el comando y compara el resultado con tu predicción.
4. Modifica el ejemplo con el ejercicio y vuelve a ejecutarlo.

```sh
cargo run --example 08_data_models
```

```rust
#[derive(Debug)]
struct Task {
    title: String,
    completed: bool,
}
impl Task {
    fn new(title: &str) -> Self {
        Self {
            title: title.to_owned(),
            completed: false,
        }
    }
    fn complete(&mut self) {
        self.completed = true;
    }
    fn summary(&self) -> String {
        format!("{}: {}", self.title, self.completed)
    }
}
fn main() {
    let mut task = Task::new("Learn Rust");
    task.complete();
    assert!(task.completed);
    println!("{}", task.summary());
}
```

## Practica

Agrega una prioridad a la tarea y un método para cambiarla.

Explica con tus palabras qué cambió y qué mensaje del compilador te ayudó. No hace falta resolverlo a la primera.

[← Índice](../../README.md) · [Siguiente →](09_enums_match.md)
