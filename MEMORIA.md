# Memoria, garbage collector y limpieza

[Español](MEMORIA.md) · [English](MEMORY.en.md)

## Qué queremos enseñar

Distinguir tres cosas: dejar de usar un valor, recuperar su memoria y cerrar sus recursos externos. Un archivo abierto, una conexión o una suscripción no se resuelven necesariamente al recoger el objeto que los representa.

## Quién administra la memoria

Rust no requiere un GC trazador para administrar sus valores habituales. Un propietario determina la vida del valor: cuando se destruye, sus campos y recursos también se liberan según sus tipos. El compilador comprueba ownership y préstamos; el destructor y el allocator realizan trabajo de liberación durante la ejecución.

## Cómo limpiar correctamente

La forma normal de limpiar es limitar el alcance del propietario. String, Vec, Box y archivos ya tienen limpieza automática. Usa drop(valor), es decir std::mem::drop, para terminar antes la vida de un valor poseído. No se llama directamente a Drop::drop ni se añade free a código seguro. Implementa Drop solo para limpieza propia que realmente necesites.

```rust
fn main() {
    {
        let text = String::from("scope owns this allocation");
        println!("{text}");
    } // text se destruye / text is dropped.
    let buffer = vec![1_u8, 2, 3];
    drop(buffer); // Consume el propietario / Consumes the owner.
    // println!("{buffer:?}"); // No se puede usar después / Cannot use afterward.
}
```

El fragmento ilustra la idea; si muestra una función o un método, debe colocarse en el contexto y con los imports del lenguaje. Consulta las lecciones de recursos para ejemplos completos.

## Qué puede salir mal

drop(referencia) no destruye su propietario. Vec::clear destruye elementos pero conserva capacidad; shrink_to_fit pide reducirla, sin garantizar que el sistema operativo muestre una bajada inmediata. Rc y Arc liberan al desaparecer el último propietario fuerte; ciclos fuertes pueden retener memoria: usa Weak cuando corresponda. Los préstamos no son propietarios y no mantienen vivo un objeto de forma independiente.

## Ejercicio para enseñar

Dibuja quién conserva cada referencia y quién posee cada recurso. Agrega un alias, una salida temprana o una excepción y explica qué se libera, cuándo y qué puede seguir vivo. Distingue los bytes lógicos, la capacidad reservada y la memoria que muestra el sistema operativo: no siempre bajan al mismo tiempo. No uses sleeps ni una llamada forzada al GC para demostrar una garantía inexistente.

## Referencias

[Drop](https://doc.rust-lang.org/book/ch15-03-drop.html) · [Vec::clear](https://doc.rust-lang.org/std/vec/struct.Vec.html#method.clear) · [Ciclos y Weak](https://doc.rust-lang.org/book/ch15-06-reference-cycles.html)

[README](README.md)
