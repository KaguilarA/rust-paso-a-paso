// ES: Variables y mutabilidad — example/leccion1_variables/_variables.md
// EN: Variables and mutability — example/leccion1_variables/_variables.en.md

// ES: const define una constante; : u32 exige un entero sin signo de 32 bits; = asigna el valor; ; termina la declaración.
// EN: const defines a constant; : u32 requires a 32-bit unsigned integer; = assigns the value; ; ends the declaration.
const LIMIT: u32 = 10;

// ES: fn declara una función; main es el punto de entrada; () indica que no recibe parámetros; { abre su cuerpo.
// EN: fn declares a function; main is the entry point; () means no parameters; { opens its body.
fn main() {
    // ES: let crea un enlace; mut permite reasignarlo. Aquí Rust infiere i32 para el entero.
    // EN: let creates a binding; mut allows reassignment. Here Rust infers i32 for the integer.
    let mut count = 1;
    // ES: += suma y guarda el resultado: equivale a count = count + 1.
    // EN: += adds and stores the result: equivalent to count = count + 1.
    count += 1;

    // ES: Las comillas dobles crean un literal de texto de tipo &str; label es inmutable.
    // EN: Double quotes create a string literal of type &str; label is immutable.
    let label = "Rust";

    // ES: Shadowing: un nuevo let oculta el enlace anterior; ahora label es usize y contiene la longitud en bytes.
    // EN: Shadowing: a new let hides the earlier binding; label is now usize and holds the byte length.
    let label = label.len();

    // ES: assert_eq! compara los dos argumentos; si difieren, provoca panic. Aquí documenta y comprueba el resultado esperado al ejecutar main.
    // EN: assert_eq! compares its two arguments and panics if they differ. Here it documents and checks the expected result when main runs.
    assert_eq!(count, 2);

    // ES: println! es una macro: ! distingue su llamada de una función. Imprime una línea; {} formatea valores, {nombre} captura un enlace y {:?} usa Debug.
    // EN: println! is a macro: ! distinguishes its call from a function. It prints a line; {} formats values, {name} captures a binding, and {:?} uses Debug.
    println!("count={count}, length={label}, limit={LIMIT}");
}
