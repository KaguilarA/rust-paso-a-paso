// ES: Modelos de datos: structs y métodos — example/leccion8_data_models/_data_models.md
// EN: Data models: structs and methods — example/leccion8_data_models/_data_models.en.md

// ES: #[...] es un atributo; derive(Debug) genera la implementación para formatear el valor con {:?}.
// EN: #[...] is an attribute; derive(Debug) generates the implementation for formatting the value with {:?}.
#[derive(Debug)]
// ES: struct define un tipo propio; cada campo tiene nombre y tipo dentro de las llaves.
// EN: struct defines a custom type; each field has a name and type inside the braces.
struct Task {
    // ES: Este campo posee su texto; la coma separa campos y puede aparecer también al final.
    // EN: This field owns its text; a comma separates fields and may also appear after the last one.
    title: String,
    // ES: Un bool representa si la tarea terminó; no requiere cadenas como "yes" o "no".
    // EN: A bool represents whether the task is complete; strings such as "yes" or "no" are unnecessary.
    completed: bool,
}

// ES: impl agrupa funciones asociadas y métodos del tipo Task.
// EN: impl groups associated functions and methods for Task.
impl Task {
    // ES: new es un nombre convencional, no una palabra especial; sin self es función asociada. Self significa Task.
    // EN: new is a conventional name, not a keyword; without self it is an associated function. Self means Task.
    fn new(title: &str) -> Self {
        // ES: Construye una instancia del tipo actual indicando los valores de sus campos.
        // EN: Construct an instance of the current type by supplying its field values.
        Self {
            // ES: to_owned copia el &str prestado a un String propio para guardarlo en la tarea.
            // EN: to_owned copies the borrowed &str into an owned String to store in the task.
            title: title.to_owned(),
            // ES: La nueva tarea comienza sin completar; este es su estado inicial.
            // EN: The new task starts incomplete; this is its initial state.
            completed: false,
        }
    }

    // ES: &mut self presta la instancia con permiso de modificar sus campos.
    // EN: &mut self borrows the instance with permission to mutate its fields.
    fn complete(&mut self) {
        // ES: self es la instancia actual; . accede al campo y = le asigna otro valor.
        // EN: self is the current instance; . accesses the field and = assigns another value.
        self.completed = true;
    }

    // ES: &self solo presta para lectura; el resultado es un String nuevo que el llamador poseerá.
    // EN: &self borrows for reading; the result is a new String owned by the caller.
    fn summary(&self) -> String {
        // ES: format! crea un String sin imprimirlo; cada {} usa el siguiente argumento en orden.
        // EN: format! creates a String without printing it; each {} uses the next argument in order.
        format!("{}: {}", self.title, self.completed)
    }
}

// ES: fn declara una función; main es el punto de entrada; () indica que no recibe parámetros; { abre su cuerpo.
// EN: fn declares a function; main is the entry point; () means no parameters; { opens its body.
fn main() {
    // ES: Task::new llama a la función asociada; mut permitirá llamar después a complete.
    // EN: Task::new calls the associated function; mut permits calling complete afterward.
    let mut task = Task::new("Learn Rust");

    // ES: La llamada con . presta automáticamente task como &mut self.
    // EN: The dot call automatically borrows task as &mut self.
    task.complete();

    // ES: assert! exige una expresión booleana verdadera; si es falsa provoca panic y señala una expectativa incumplida.
    // EN: assert! requires a true boolean expression; false causes a panic and identifies an unmet expectation.
    assert!(task.completed);

    // ES: println! es una macro: ! distingue su llamada de una función. Imprime una línea; {} formatea valores, {nombre} captura un enlace y {:?} usa Debug.
    // EN: println! is a macro: ! distinguishes its call from a function. It prints a line; {} formats values, {name} captures a binding, and {:?} uses Debug.
    println!("{}", task.summary());
}
