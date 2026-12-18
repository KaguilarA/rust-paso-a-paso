// ES: Liberación de memoria con ownership, Drop y drop.
// EN: Memory release through ownership, Drop, and drop.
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
        // ES: El objeto pertenece a este alcance; no escribimos un free manual.
        // EN: This scope owns the object; we write no manual free.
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
    // ES: std::mem::drop consume el propietario y ejecuta su limpieza antes.
    // EN: std::mem::drop consumes the owner and runs cleanup early.
    drop(early);
    assert_eq!(dropped.get(), 2);
    let mut buffer = vec![String::from("Rust"), String::from("memory")];
    let capacity = buffer.capacity();
    buffer.clear();
    assert!(buffer.is_empty());
    assert_eq!(buffer.capacity(), capacity);
    // ES: clear libera elementos, pero el Vec conserva su reserva hasta reducirla o destruirse.
    // EN: clear drops elements, but Vec retains its allocation until shrinking or destruction.
    drop(buffer);
    let owned = String::from("borrowed");
    let reference = &owned;
    println!("{reference}");
    // ES: Tras el último uso del préstamo se puede mover y destruir el propietario.
    // EN: After the borrow’s last use, the owner can be moved and destroyed.
    drop(owned);
    println!("Cleanup checked / Limpieza comprobada");
}
