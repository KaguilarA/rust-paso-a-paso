// ES: Colecciones — example/leccion11_collections/_collections.md
// EN: Collections — example/leccion11_collections/_collections.en.md

// ES: use trae HashMap al ámbito; std es la biblioteca estándar y :: separa partes de la ruta.
// EN: use brings HashMap into scope; std is the standard library and :: separates path segments.
use std::collections::HashMap;

// ES: fn declara una función; main es el punto de entrada; () indica que no recibe parámetros; { abre su cuerpo.
// EN: fn declares a function; main is the entry point; () means no parameters; { opens its body.
fn main() {
    // ES: vec! construye un Vec que puede crecer; aquí contiene vistas &str de literales.
    // EN: vec! constructs a growable Vec; here it contains &str views of literals.
    let mut topics = vec!["variables", "functions"];
    // ES: push agrega un elemento al final y necesita acceso mutable al Vec.
    // EN: push appends an element and needs mutable access to the Vec.
    topics.push("ownership");

    // ES: Rust infiere HashMap<&str, i32> a partir de las operaciones que siguen.
    // EN: Rust infers HashMap<&str, i32> from the operations that follow.
    let mut counts = HashMap::new();
    // ES: Recorremos prestando el Vec para conservarlo; cada topic es &&str.
    // EN: Iterate by borrowing the Vec so we keep it; each topic is &&str.

    for topic in &topics {
        // ES: *topic obtiene &str; entry busca la clave; or_insert(0) entrega &mut i32; el * exterior modifica ese contador.
        // EN: *topic obtains &str; entry looks up the key; or_insert(0) returns &mut i32; the outer * mutates that counter.
        *counts.entry(*topic).or_insert(0) += 1;
    }

    // ES: assert_eq! compara los dos argumentos; si difieren, provoca panic. Aquí documenta y comprueba el resultado esperado al ejecutar main.
    // EN: assert_eq! compares its two arguments and panics if they differ. Here it documents and checks the expected result when main runs.
    assert_eq!(counts.get("ownership"), Some(&1));

    // ES: println! es una macro: ! distingue su llamada de una función. Imprime una línea; {} formatea valores, {nombre} captura un enlace y {:?} usa Debug.
    // EN: println! is a macro: ! distinguishes its call from a function. It prints a line; {} formats values, {name} captures a binding, and {:?} uses Debug.
    println!("{topics:?}");
}
