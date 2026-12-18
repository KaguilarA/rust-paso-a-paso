# 08. Modelos de datos: structs y métodos

[Español](_data_models.md) · [English](_data_models.en.md)

[¿Primera vez con Rust? Lee la lección 00](../../docs/es/00_start_here.md). Los comentarios del ejemplo explican las instrucciones y los símbolos al usarlos.

[Guía para ejecutar las lecciones](../../GUIA_EJECUCION.md)

## Qué enseña exactamente este archivo

Este archivo es una lección de Rust: cada operación del ejemplo corresponde a un objetivo observable.

| Sintaxis o bloque | Lo que debes poder explicar o demostrar |
| --- | --- |
| `struct Task` | Agrupar title y completed en un modelo de datos. |
| `impl; Self; Task::new` | Diferenciar una función asociada de un método con self. |
| `&mut self; complete` | Modificar el estado de una tarea mediante un préstamo mutable. |
| `&self; summary; format!` | Leer el estado y devolver un String nuevo sin mover sus campos. |

Para enseñar: pide que se lea el código en orden, se prediga su resultado y se explique el ejercicio sin copiar los comentarios. El código fuente y esta guía forman una sola lección.

## Qué aprenderás

Un `struct` agrupa campos con nombre. `impl` define comportamiento. `&self` presta la instancia y `&mut self` permite modificarla. `Self` representa el tipo del bloque.

## Paso a paso

1. Abre el [ejemplo](_data_models.rs) y lee las operaciones de arriba abajo.
2. Antes de ejecutarlo, predice la salida y explica cada `assert`.
3. Ejecuta el comando y compara el resultado con tu predicción.
4. Modifica el ejemplo con el ejercicio y vuelve a ejecutarlo.

```sh
cargo run --example leccion8_data_models
```

```rust
// #[...] es un atributo; derive(Debug) genera la implementación para formatear el valor con {:?}.
#[derive(Debug)]
// struct define un tipo propio; cada campo tiene nombre y tipo dentro de las llaves.
struct Task {
    // Este campo posee su texto; la coma separa campos y puede aparecer también al final.
    title: String,
    // Un bool representa si la tarea terminó; no requiere cadenas como "yes" o "no".
    completed: bool,
}

// impl agrupa funciones asociadas y métodos del tipo Task.
impl Task {
    // new es un nombre convencional, no una palabra especial; sin self es función asociada. Self significa Task.
    fn new(title: &str) -> Self {
        // Construye una instancia del tipo actual indicando los valores de sus campos.
        Self {
            // to_owned copia el &str prestado a un String propio para guardarlo en la tarea.
            title: title.to_owned(),
            // La nueva tarea comienza sin completar; este es su estado inicial.
            completed: false,
        }
    }

    // &mut self presta la instancia con permiso de modificar sus campos.
    fn complete(&mut self) {
        // self es la instancia actual; . accede al campo y = le asigna otro valor.
        self.completed = true;
    }

    // &self solo presta para lectura; el resultado es un String nuevo que el llamador poseerá.
    fn summary(&self) -> String {
        // format! crea un String sin imprimirlo; cada {} usa el siguiente argumento en orden.
        format!("{}: {}", self.title, self.completed)
    }
}

// fn declara una función; main es el punto de entrada; () indica que no recibe parámetros; { abre su cuerpo.
fn main() {
    // Task::new llama a la función asociada; mut permitirá llamar después a complete.
    let mut task = Task::new("Learn Rust");

    // La llamada con . presta automáticamente task como &mut self.
    task.complete();

    // assert! exige una expresión booleana verdadera; si es falsa provoca panic y señala una expectativa incumplida.
    assert!(task.completed);

    // println! es una macro: ! distingue su llamada de una función. Imprime una línea; {} formatea valores, {nombre} captura un enlace y {:?} usa Debug.
    println!("{}", task.summary());
}
```

## Practica

Agrega una prioridad a la tarea y un método para cambiarla.

Explica con tus palabras qué cambió y qué mensaje del compilador te ayudó. No hace falta resolverlo a la primera.

[← Índice](../../README.md) · [Siguiente →](../leccion9_enums_match/_enums_match.md)
