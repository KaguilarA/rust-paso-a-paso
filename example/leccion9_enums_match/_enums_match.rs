// ES: Enums y pattern matching — example/leccion9_enums_match/_enums_match.md
// EN: Enums and pattern matching — example/leccion9_enums_match/_enums_match.en.md

// ES: enum define variantes alternativas; un valor solo pertenece a una variante a la vez.
// EN: enum defines alternative variants; a value belongs to only one variant at a time.
enum Status {
    // ES: Variante sin datos: representa una tarea pendiente.
    // EN: Variant without data: represents a pending task.
    Pending,
    // ES: Esta variante transporta un u8; el tipo permite 0..=255, no valida automáticamente un porcentaje 0..=100.
    // EN: This variant carries a u8; the type allows 0..=255 and does not automatically validate a 0..=100 percentage.
    InProgress(u8),
    // ES: Otra variante sin datos: representa una tarea terminada.
    // EN: Another variant without data: represents a completed task.
    Done,
}

// ES: Recibe Status por valor: esta llamada toma su propiedad, ya que no implementamos Copy.
// EN: Receives Status by value: the call takes ownership because we did not implement Copy.
fn describe(status: Status) -> String {
    // ES: match inspecciona la variante; el compilador exige cubrir todas las posibilidades.
    // EN: match inspects the variant; the compiler requires covering every possibility.
    match status {
        // ES: :: selecciona la variante; => separa patrón y resultado de esta rama.
        // EN: :: selects the variant; => separates this arm’s pattern from its result.
        Status::Pending => "pending".to_owned(),
        // ES: El patrón extrae el dato interno en percent; la rama produce un String.
        // EN: The pattern extracts the contained data into percent; the arm produces a String.
        Status::InProgress(percent) => format!("{percent}%"),
        // ES: Todas las ramas producen el mismo tipo, String, para que match tenga un tipo único.
        // EN: Every arm produces the same type, String, so match has one consistent type.
        Status::Done => "done".to_owned(),
    }
}

// ES: fn declara una función; main es el punto de entrada; () indica que no recibe parámetros; { abre su cuerpo.
// EN: fn declares a function; main is the entry point; () means no parameters; { opens its body.
fn main() {
    // ES: assert_eq! compara los dos argumentos; si difieren, provoca panic. Aquí documenta y comprueba el resultado esperado al ejecutar main.
    // EN: assert_eq! compares its two arguments and panics if they differ. Here it documents and checks the expected result when main runs.
    assert_eq!(describe(Status::Pending), "pending");

    // ES: assert_eq! compara los dos argumentos; si difieren, provoca panic. Aquí documenta y comprueba el resultado esperado al ejecutar main.
    // EN: assert_eq! compares its two arguments and panics if they differ. Here it documents and checks the expected result when main runs.
    assert_eq!(describe(Status::Done), "done");

    // ES: println! es una macro: ! distingue su llamada de una función. Imprime una línea; {} formatea valores, {nombre} captura un enlace y {:?} usa Debug.
    // EN: println! is a macro: ! distinguishes its call from a function. It prints a line; {} formats values, {name} captures a binding, and {:?} uses Debug.
    println!("{}", describe(Status::InProgress(50)));
}
