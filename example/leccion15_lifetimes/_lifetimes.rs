// ES: Lifetimes de referencias — example/leccion15_lifetimes/_lifetimes.md
// EN: Reference lifetimes — example/leccion15_lifetimes/_lifetimes.en.md

// ES: <'a> declara un lifetime; vincula la referencia devuelta a un periodo válido para ambas entradas, sin prolongarlas.
// EN: <'a> declares a lifetime; it ties the returned reference to a period valid for both inputs without extending them.
fn longer<'a>(left: &'a str, right: &'a str) -> &'a str {
    // ES: Comparamos longitudes en bytes; >= incluye el caso de igualdad.
    // EN: Compare lengths in bytes; >= includes equality.
    if left.len() >= right.len() {
        // ES: Devuelve la referencia izquierda sin copiar el texto ni tomar su propiedad.
        // EN: Return the left reference without copying the text or taking ownership.
        left
    // ES: else elige la alternativa cuando la condición anterior es falsa.
    // EN: else chooses the alternative when the preceding condition is false.
    } else {
        // ES: Devuelve la otra referencia; ambas ramas deben cumplir el lifetime de la firma.
        // EN: Return the other reference; both branches must satisfy the signature’s lifetime.
        right
    }
}

// ES: fn declara una función; main es el punto de entrada; () indica que no recibe parámetros; { abre su cuerpo.
// EN: fn declares a function; main is the entry point; () means no parameters; { opens its body.
fn main() {
    // ES: El primer String vive en este bloque main y conserva su propiedad.
    // EN: The first String lives in this main block and retains ownership.
    let first = String::from("Rust");
    // ES: El segundo String también vive hasta el final de este bloque.
    // EN: The second String also lives until the end of this block.
    let second = String::from("ownership");
    // ES: Prestamos ambos valores; result solo puede usarse mientras los préstamos sigan siendo válidos.
    // EN: Borrow both values; result may only be used while those borrows remain valid.
    let result = longer(&first, &second);

    // ES: assert_eq! compara los dos argumentos; si difieren, provoca panic. Aquí documenta y comprueba el resultado esperado al ejecutar main.
    // EN: assert_eq! compares its two arguments and panics if they differ. Here it documents and checks the expected result when main runs.
    assert_eq!(result, "ownership");

    // ES: println! es una macro: ! distingue su llamada de una función. Imprime una línea; {} formatea valores, {nombre} captura un enlace y {:?} usa Debug.
    // EN: println! is a macro: ! distinguishes its call from a function. It prints a line; {} formats values, {name} captures a binding, and {:?} uses Debug.
    println!("{result}");
}
