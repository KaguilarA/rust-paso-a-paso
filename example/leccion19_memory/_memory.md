# 19. Liberación de memoria en Rust

[Español](_memory.md) · [English](_memory.en.md)

Enseñamos alcance, destructor Drop, liberación anticipada con drop, capacidad retenida por Vec::clear y el último uso de una referencia. Los contadores comprueban que los destructores se ejecutan sin depender del uso de RAM observado por el sistema.

```sh
cargo run --example leccion19_memory
```

[Guía completa de memoria y GC](../../MEMORIA.md)

```rust
use std::cell::Cell;
use std::rc::Rc;

struct Tracked {
    name: &'static str,
    dropped: Rc<Cell<u32>>,
}
impl Drop for Tracked {
    fn drop(&mut self) {
        self.dropped.set(self.dropped.get() + 1);
        println!("Drop: {}", self.name);
    }
}
fn main() {
    let dropped = Rc::new(Cell::new(0));
    {
        // El objeto pertenece a este alcance; no escribimos un free manual.
        let value = Tracked {
            name: "scope",
            dropped: Rc::clone(&dropped),
        };
        println!("Using / Usando: {}", value.name);
    }
    assert_eq!(dropped.get(), 1);
    let early = Tracked {
        name: "early",
        dropped: Rc::clone(&dropped),
    };
    // std::mem::drop consume el propietario y ejecuta su limpieza antes.
    drop(early);
    assert_eq!(dropped.get(), 2);
    let mut buffer = vec![String::from("Rust"), String::from("memory")];
    let capacity = buffer.capacity();
    buffer.clear();
    assert!(buffer.is_empty());
    assert_eq!(buffer.capacity(), capacity);
    // clear libera elementos, pero el Vec conserva su reserva hasta reducirla o destruirse.
    drop(buffer);
    let owned = String::from("borrowed");
    let reference = &owned;
    println!("{reference}");
    // Tras el último uso del préstamo se puede mover y destruir el propietario.
    drop(owned);
    println!("Cleanup checked / Limpieza comprobada");
}
```
