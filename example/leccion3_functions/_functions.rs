// ES: Funciones y expresiones — example/leccion3_functions/_functions.md
// EN: Functions and expressions — example/leccion3_functions/_functions.en.md

// ES: Los parámetros se separan con comas y requieren tipos; -> i32 declara el tipo devuelto.
// EN: Parameters are comma-separated and need types; -> i32 declares the return type.
fn add(left: i32, right: i32) -> i32 {
    // ES: Sin ;, esta expresión es el retorno implícito. Con ; produciría () y no cumpliría la firma.
    // EN: Without ;, this expression is the implicit return. With ; it would produce () and violate the signature.
    left + right
}

// ES: fn declara una función; main es el punto de entrada; () indica que no recibe parámetros; { abre su cuerpo.
// EN: fn declares a function; main is the entry point; () means no parameters; { opens its body.
fn main() {
    // ES: Los paréntesis llaman a add con dos argumentos; el valor devuelto se guarda en total.
    // EN: Parentheses call add with two arguments; the return value is stored in total.
    let total = add(2, 3);

    // ES: assert_eq! compara los dos argumentos; si difieren, provoca panic. Aquí documenta y comprueba el resultado esperado al ejecutar main.
    // EN: assert_eq! compares its two arguments and panics if they differ. Here it documents and checks the expected result when main runs.
    assert_eq!(total, 5);

    // ES: println! es una macro: ! distingue su llamada de una función. Imprime una línea; {} formatea valores, {nombre} captura un enlace y {:?} usa Debug.
    // EN: println! is a macro: ! distinguishes its call from a function. It prints a line; {} formats values, {name} captures a binding, and {:?} uses Debug.
    println!("2 + 3 = {total}");
}
