# 18. OOP vs DOP en Rust

[Español](_oop_vs_dop.md) · [English](_oop_vs_dop.en.md)

Rust permite varias ideas de OOP: un `struct` tiene estado, `impl` aporta métodos, los módulos controlan privacidad y los traits describen comportamiento compartido. No tiene herencia de clases. Por eso no es correcto decir «Rust no tiene OOP y solo usa DOP». [OOP en el libro oficial](https://doc.rust-lang.org/book/ch18-00-oop.html).

## Cómo trabaja Rust con OOP

| Necesidad | Herramienta de Rust | En el ejemplo |
| --- | --- | --- |
| Estado y operaciones | `struct` + `impl` | `Task` y `complete(&mut self)` |
| Encapsulación | Campos privados, módulos y API `pub` | main no puede escribir `task.completed` |
| Interfaz de comportamiento | `trait` e implementación explícita | `Summary` para Task y TaskReport |
| Polimorfismo estático | Genéricos con límites | `static_summary<T: Summary>` |
| Polimorfismo dinámico | Referencia `&dyn Trait` | `dynamic_summary(&dyn Summary)` |
| Reutilización sin herencia | Composición y delegación | TaskReport contiene Task y usa su summary |
| Variantes conocidas | `enum` y `match` | Alternativa cerrada; se practica en la lección 9 |

Un `impl` no crea una relación «es un» entre structs. Un trait tampoco hereda campos. Un trait puede exigir otros traits, pero eso no crea una jerarquía de clases. La privacidad es por módulos; no es un sistema de permisos por objeto. Los trait objects usados con `dyn` deben ser compatibles con despacho dinámico; no todo trait puede utilizarse así. [Características y diferencias](https://doc.rust-lang.org/book/ch18-01-what-is-oo.html).

Ownership sigue aplicándose con métodos: `&self` presta para leer, `&mut self` presta para modificar y `self` por valor consume o mueve la instancia salvo tipos Copy. En el ejemplo, completar presta la tarea y crear TaskReport la mueve. No hay recolector de basura implícito por usar un estilo orientado a objetos.

## OOP frente a DOP: una alternativa de diseño

Aquí DOP significa **programación orientada a datos**: hacer explícitas las estructuras de datos y separar sus transformaciones. El término se usa de varias formas; no es una característica obligatoria de Rust ni una clasificación universal. Tampoco significa automáticamente programación funcional ni diseño orientado a datos para optimizar memoria y caché.

En `oop`, una tarea oculta campos y ofrece métodos. En `data_first`, TaskData expone datos y las funciones complete/summary operan sobre ellos. Ambos caminos producen el mismo resultado y la prueba verifica esa equivalencia. El segundo reduce la necesidad de una jerarquía de objetos, pero exponer campos también permite cambios que pueden romper invariantes: separar datos no valida por sí solo el dominio.

| Decisión | Un estilo con objetos ayuda cuando… | Un estilo centrado en datos ayuda cuando… |
| --- | --- | --- |
| Invariantes | Una API debe controlar cambios de estado | Hay transformaciones explícitas con validación clara |
| Variantes | Se necesita comportamiento intercambiable por trait | Un enum describe un conjunto conocido y match lo procesa |
| Procesamiento | Operaciones giran alrededor de cada entidad | Se recorren conjuntos de datos con pipelines claros |
| Reutilización | Composición conecta servicios y responsabilidades | Funciones reutilizables operan sobre estructuras simples |

Son opciones que se pueden combinar. No llamamos «tradicional» a una única forma correcta ni prometemos mejor rendimiento por cambiar métodos por funciones. Esta lección no es un benchmark. En proyectos reales compara claridad, invariantes, extensibilidad, propiedad y medidas de rendimiento cuando sean relevantes.

## Ejecutar y enseñar

```sh
cargo run --example leccion18_oop_vs_dop
```

Identifica quién posee el estado, quién lo modifica y qué contrato permite sustituir un comportamiento. Predice la salida y explica por qué el servicio o informe contiene otro valor en lugar de heredar de él.

```rust
// Este módulo oculta campos y expone operaciones: encapsulación sin una clase base.
mod oop {
    pub trait Summary {
        fn summary(&self) -> String;
    }

    pub struct Task {
        title: String,
        completed: bool,
    }

    impl Task {
        pub fn new(title: &str) -> Self {
            Self {
                title: title.to_owned(),
                completed: false,
            }
        }
        // El método modifica estado mediante un préstamo exclusivo; no transfiere propiedad.
        pub fn complete(&mut self) {
            self.completed = true;
        }
    }

    impl Summary for Task {
        fn summary(&self) -> String {
            format!("{}: {}", self.title, self.completed)
        }
    }

    // Composición: el informe contiene una tarea; no hereda de Task.
    pub struct TaskReport {
        task: Task,
    }
    impl TaskReport {
        pub fn new(task: Task) -> Self {
            Self { task }
        }
    }
    impl Summary for TaskReport {
        fn summary(&self) -> String {
            format!("Report / Informe: {}", self.task.summary())
        }
    }
}

// Aquí los datos se separan de las transformaciones; no afirmamos optimizar la caché.
mod data_first {
    pub struct TaskData {
        pub title: String,
        pub completed: bool,
    }
    pub fn complete(task: &mut TaskData) {
        task.completed = true;
    }
    pub fn summary(task: &TaskData) -> String {
        format!("{}: {}", task.title, task.completed)
    }
}

// El genérico usa despacho estático y una restricción de comportamiento.
fn static_summary<T: oop::Summary>(item: &T) -> String {
    item.summary()
}

// dyn permite elegir la implementación en ejecución mediante un trait object prestado.
fn dynamic_summary(item: &dyn oop::Summary) -> String {
    item.summary()
}

fn main() {
    let mut task = oop::Task::new("Learn Rust");
    task.complete();
    let object_result = static_summary(&task);
    println!("OOP: {}", dynamic_summary(&task));
    // Mover task al informe transfiere propiedad; no es herencia ni copia implícita.
    let report = oop::TaskReport::new(task);
    println!("{}", dynamic_summary(&report));

    let mut data = data_first::TaskData {
        title: "Learn Rust".to_owned(),
        completed: false,
    };
    data_first::complete(&mut data);
    let data_result = data_first::summary(&data);
    println!("Data first / Datos primero: {data_result}");
    assert_eq!(object_result, data_result);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn object_and_data_styles_have_equivalent_results() {
        let mut object = oop::Task::new("Rust");
        object.complete();
        let mut data = data_first::TaskData {
            title: "Rust".to_owned(),
            completed: false,
        };
        data_first::complete(&mut data);
        assert_eq!(static_summary(&object), data_first::summary(&data));
        assert_eq!(dynamic_summary(&object), "Rust: true");
    }
    #[test]
    fn composition_works_with_the_same_trait() {
        let report = oop::TaskReport::new(oop::Task::new("Rust"));
        assert_eq!(dynamic_summary(&report), "Report / Informe: Rust: false");
    }
}
```

## Practica

Añade una segunda implementación del contrato sin modificar el consumidor. Compara esa solución con una función que transforme datos explícitos; describe qué invariantes protege cada diseño.

[README](../../README.md) · [Guía de ejecución](../../GUIA_EJECUCION.md)
