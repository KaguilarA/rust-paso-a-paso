// ES: Ownership y movimientos — example/leccion5_ownership/_ownership.md
// EN: Ownership and moves — example/leccion5_ownership/_ownership.en.md

// ES: fn declara una función; main es el punto de entrada; () indica que no recibe parámetros; { abre su cuerpo.
// EN: fn declares a function; main is the entry point; () means no parameters; { opens its body.
fn main() {
    // ES: String posee texto que puede crecer; :: accede a from, una función asociada que crea el valor.
    // EN: String owns text that can grow; :: accesses from, an associated function that creates the value.
    let original = String::from("Rust");
    // ES: Se mueve la propiedad del String; original ya no puede usarse. El contenido no se clona.
    // EN: Ownership of the String moves; original can no longer be used. The content is not cloned.
    let moved = original;
    // println!("{original}"); // E0382: value moved / valor movido
    // ES: . llama a un método; clone crea otra copia del texto con propiedad independiente.
    // EN: . calls a method; clone creates another copy of the text with independent ownership.
    let cloned = moved.clone();
    // ES: Este entero es i32 e implementa Copy, a diferencia de String.
    // EN: This integer is i32 and implements Copy, unlike String.
    let number = 42;
    // ES: Copy permite conservar ambos enlaces utilizables después de esta asignación.
    // EN: Copy keeps both bindings usable after this assignment.
    let copied = number;

    // ES: assert_eq! compara los dos argumentos; si difieren, provoca panic. Aquí documenta y comprueba el resultado esperado al ejecutar main.
    // EN: assert_eq! compares its two arguments and panics if they differ. Here it documents and checks the expected result when main runs.
    assert_eq!(moved, cloned);

    // ES: println! es una macro: ! distingue su llamada de una función. Imprime una línea; {} formatea valores, {nombre} captura un enlace y {:?} usa Debug.
    // EN: println! is a macro: ! distinguishes its call from a function. It prints a line; {} formats values, {name} captures a binding, and {:?} uses Debug.
    println!("{moved}, {cloned}, {number}, {copied}");
}
