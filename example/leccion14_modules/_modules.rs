// ES: Módulos y visibilidad — example/leccion14_modules/_modules.md
// EN: Modules and visibility — example/leccion14_modules/_modules.en.md

// ES: mod crea un espacio de nombres; sus elementos son privados por defecto.
// EN: mod creates a namespace; its items are private by default.
mod learning {
    // ES: pub permite llamar a greeting desde el módulo padre; name es texto prestado.
    // EN: pub lets the parent module call greeting; name is borrowed text.
    pub fn greeting(name: &str) -> String {
        // ES: La función pública puede usar prefix, que es privada dentro del mismo módulo.
        // EN: The public function can use prefix, which is private within the same module.
        format!("{} {name}", prefix())
    }
    // ES: 'static indica que la referencia devuelta es válida durante todo el programa, como este literal.
    // EN: 'static means the returned reference is valid for the entire program, as this literal is.
    fn prefix() -> &'static str {
        // ES: El literal de texto puede devolverse prestado; no hace falta crear un String.
        // EN: The string literal can be returned by reference; no String allocation is needed.
        "Hello / Hola"
    }
}

// ES: Importamos greeting para poder llamarla sin escribir learning:: cada vez.
// EN: Import greeting so we can call it without writing learning:: each time.
use learning::greeting;

// ES: fn declara una función; main es el punto de entrada; () indica que no recibe parámetros; { abre su cuerpo.
// EN: fn declares a function; main is the entry point; () means no parameters; { opens its body.
fn main() {
    // ES: assert_eq! compara los dos argumentos; si difieren, provoca panic. Aquí documenta y comprueba el resultado esperado al ejecutar main.
    // EN: assert_eq! compares its two arguments and panics if they differ. Here it documents and checks the expected result when main runs.
    assert_eq!(greeting("Rust"), "Hello / Hola Rust");

    // ES: println! es una macro: ! distingue su llamada de una función. Imprime una línea; {} formatea valores, {nombre} captura un enlace y {:?} usa Debug.
    // EN: println! is a macro: ! distinguishes its call from a function. It prints a line; {} formats values, {name} captures a binding, and {:?} uses Debug.
    println!("{}", greeting("Rust"));
}
