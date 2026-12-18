// ES: Traits y genéricos — example/leccion12_traits_generics/_traits_generics.md
// EN: Traits and generics — example/leccion12_traits_generics/_traits_generics.en.md

// ES: Un trait declara un comportamiento que distintos tipos pueden implementar.
// EN: A trait declares behavior that different types can implement.
trait Summary {
    // ES: Esta firma exige un método de lectura que devuelva String; ; indica que aquí no hay cuerpo por defecto.
    // EN: This signature requires a read-only method returning String; ; means there is no default body here.
    fn summary(&self) -> String;
}

// ES: Este tipo de datos tendrá una implementación del trait Summary.
// EN: This data type will have an implementation of the Summary trait.
struct Lesson {
    // ES: Este campo posee su texto; la coma separa campos y puede aparecer también al final.
    // EN: This field owns its text; a comma separates fields and may also appear after the last one.
    title: String,
}

// ES: Implementamos el contrato Summary para Lesson; el método debe cumplir la firma del trait.
// EN: Implement the Summary contract for Lesson; the method must match the trait signature.
impl Summary for Lesson {
    // ES: &self solo presta para lectura; el resultado es un String nuevo que el llamador poseerá.
    // EN: &self borrows for reading; the result is a new String owned by the caller.
    fn summary(&self) -> String {
        // ES: Construye el texto que describe esta lección sin mover el título de self.
        // EN: Build the lesson description without moving the title out of self.
        format!("Lesson: {}", self.title)
    }
}

// ES: <T: Summary> declara un tipo genérico con un límite; acepta una referencia a cualquier T que implemente Summary.
// EN: <T: Summary> declares a generic type with a bound; accepts a reference to any T implementing Summary.
fn display<T: Summary>(item: &T) {
    // ES: println! es una macro: ! distingue su llamada de una función. Imprime una línea; {} formatea valores, {nombre} captura un enlace y {:?} usa Debug.
    // EN: println! is a macro: ! distinguishes its call from a function. It prints a line; {} formats values, {name} captures a binding, and {:?} uses Debug.
    println!("{}", item.summary());
}

// ES: fn declara una función; main es el punto de entrada; () indica que no recibe parámetros; { abre su cuerpo.
// EN: fn declares a function; main is the entry point; () means no parameters; { opens its body.
fn main() {
    // ES: Instanciamos el struct por nombre; cada campo debe recibir un valor válido.
    // EN: Instantiate the struct by name; each field must receive a valid value.
    let lesson = Lesson {
        // ES: El literal &str se convierte en un String propio para el campo title.
        // EN: Convert the &str literal into an owned String for the title field.
        title: "Traits".to_owned(),
    };

    // ES: assert_eq! compara los dos argumentos; si difieren, provoca panic. Aquí documenta y comprueba el resultado esperado al ejecutar main.
    // EN: assert_eq! compares its two arguments and panics if they differ. Here it documents and checks the expected result when main runs.
    assert_eq!(lesson.summary(), "Lesson: Traits");

    // ES: Rust infiere T = Lesson; & presta la lección para evitar moverla.
    // EN: Rust infers T = Lesson; & borrows the lesson to avoid moving it.
    display(&lesson);
}
