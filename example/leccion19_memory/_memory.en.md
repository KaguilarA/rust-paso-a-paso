# 19. Memory release in Rust

[Español](_memory.md) · [English](_memory.en.md)

We teach scope, the Drop destructor, early release using drop, Vec::clear capacity retention, and a reference’s last use. Counters check destructor execution without depending on OS-reported RAM.

```sh
cargo run --example leccion19_memory
```

[Full memory and GC guide](../../MEMORY.en.md)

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
        // This scope owns the object; we write no manual free.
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
    // std::mem::drop consumes the owner and runs cleanup early.
    drop(early);
    assert_eq!(dropped.get(), 2);
    let mut buffer = vec![String::from("Rust"), String::from("memory")];
    let capacity = buffer.capacity();
    buffer.clear();
    assert!(buffer.is_empty());
    assert_eq!(buffer.capacity(), capacity);
    // clear drops elements, but Vec retains its allocation until shrinking or destruction.
    drop(buffer);
    let owned = String::from("borrowed");
    let reference = &owned;
    println!("{reference}");
    // After the borrow’s last use, the owner can be moved and destroyed.
    drop(owned);
    println!("Cleanup checked / Limpieza comprobada");
}
```
