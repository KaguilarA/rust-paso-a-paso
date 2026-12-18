# Memory, garbage collection, and cleanup

[Español](MEMORIA.md) · [English](MEMORY.en.md)

## What we want to teach

Distinguish three things: stopping use of a value, reclaiming its memory, and closing external resources. Collecting an object does not necessarily resolve an open file, connection, or subscription it represents.

## Who manages memory

Rust does not require a tracing GC for ordinary values. An owner determines a value’s lifetime: when destroyed, its fields and resources are also released according to their types. The compiler checks ownership and borrows; destructors and the allocator perform release work at runtime.

## How to clean up correctly

Normal cleanup means limiting the owner’s scope. String, Vec, Box, and files already have automatic cleanup. Use drop(value), meaning std::mem::drop, to end an owned value’s lifetime early. Do not call Drop::drop directly or add free to safe code. Implement Drop only for custom cleanup you actually need.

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

This fragment illustrates the idea; a function or method needs its language context and imports. See the resource lessons for complete examples.

## What can go wrong

drop(reference) does not destroy its owner. Vec::clear drops elements but retains capacity; shrink_to_fit requests a reduction without guaranteeing an immediate operating-system memory decrease. Rc and Arc release after the last strong owner disappears; strong cycles can retain memory, so use Weak where appropriate. Borrows are not owners and do not independently keep an object alive.

## Teaching exercise

Draw who retains each reference and who owns each resource. Add an alias, early return, or exception and explain what is released, when, and what may remain alive. Distinguish logical bytes, reserved capacity, and OS-reported memory: they do not always decrease together. Do not use sleeps or forced GC to demonstrate a nonexistent guarantee.

## References

[Drop](https://doc.rust-lang.org/book/ch15-03-drop.html) · [Vec::clear](https://doc.rust-lang.org/std/vec/struct.Vec.html#method.clear) · [Ciclos y Weak](https://doc.rust-lang.org/book/ch15-06-reference-cycles.html)

[README](README.en.md)
