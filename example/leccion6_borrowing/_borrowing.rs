// ES: Referencias y préstamos — example/leccion6_borrowing/_borrowing.md
// EN: References and borrowing — example/leccion6_borrowing/_borrowing.en.md

// ES: &str presta una vista de texto; usize es el entero sin signo usado para longitudes e índices.
// EN: &str borrows a text view; usize is the unsigned integer used for lengths and indices.
fn byte_length(text: &str) -> usize {
    // ES: Devuelve bytes sin tomar propiedad del texto; aquí la falta de ; devuelve el resultado.
    // EN: Returns bytes without taking ownership of the text; no ; returns the result.
    text.len()
}

// ES: &mut presta acceso exclusivo para modificar el String. Sin ->, la función devuelve ().
// EN: &mut borrows exclusive access to mutate the String. Without ->, the function returns ().
fn append_mark(text: &mut String) {
    // ES: push agrega un char al String prestado; no reemplaza a su propietario.
    // EN: push appends a char to the borrowed String; it does not replace its owner.
    text.push('!');
}

// ES: fn declara una función; main es el punto de entrada; () indica que no recibe parámetros; { abre su cuerpo.
// EN: fn declares a function; main is the entry point; () means no parameters; { opens its body.
fn main() {
    // ES: El propietario debe declarar mut para permitir después un préstamo mutable.
    // EN: The owner must declare mut to allow a mutable borrow later.
    let mut text = String::from("Rust");

    // ES: &text presta el String; Rust adapta &String a &str. Tras la llamada podemos volver a usar text.
    // EN: &text borrows the String; Rust coerces &String to &str. We can use text again after the call.
    assert_eq!(byte_length(&text), 4);

    // ES: &mut text crea el préstamo exclusivo durante la llamada; el String original acaba en Rust!.
    // EN: &mut text creates the exclusive borrow during the call; the original String ends up as Rust!.
    append_mark(&mut text);

    // ES: println! es una macro: ! distingue su llamada de una función. Imprime una línea; {} formatea valores, {nombre} captura un enlace y {:?} usa Debug.
    // EN: println! is a macro: ! distinguishes its call from a function. It prints a line; {} formats values, {name} captures a binding, and {:?} uses Debug.
    println!("{text}");
}
