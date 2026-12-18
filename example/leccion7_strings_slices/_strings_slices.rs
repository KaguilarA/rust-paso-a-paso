// ES: Strings y slices — example/leccion7_strings_slices/_strings_slices.md
// EN: Strings and slices — example/leccion7_strings_slices/_strings_slices.en.md

// ES: fn declara una función; main es el punto de entrada; () indica que no recibe parámetros; { abre su cuerpo.
// EN: fn declares a function; main is the entry point; () means no parameters; { opens its body.
fn main() {
    // ES: En UTF-8, é ocupa dos bytes; el texto completo tiene cinco bytes y cuatro valores char.
    // EN: In UTF-8, é uses two bytes; the whole text has five bytes and four char values.
    let text = String::from("café");
    // ES: Una vista prestada no copia el texto y no puede sobrevivir al String al que apunta.
    // EN: A borrowed view does not copy the text and cannot outlive the String it points to.
    let view: &str = &text;
    // ES: El array tiene cuatro elementos; sus índices son 0, 1, 2 y 3.
    // EN: The array has four elements; its indices are 0, 1, 2, and 3.
    let numbers = [1, 2, 3, 4];
    // ES: &[i32] es un slice prestado; 1..3 incluye los índices 1 y 2, no el 3.
    // EN: &[i32] is a borrowed slice; 1..3 includes indices 1 and 2, not 3.
    let middle: &[i32] = &numbers[1..3];

    // ES: assert_eq! compara los dos argumentos; si difieren, provoca panic. Aquí documenta y comprueba el resultado esperado al ejecutar main.
    // EN: assert_eq! compares its two arguments and panics if they differ. Here it documents and checks the expected result when main runs.
    assert_eq!(view.len(), 5);

    // ES: chars recorre valores escalares Unicode; no necesariamente caracteres visuales completos (grafemas).
    // EN: chars iterates Unicode scalar values, not necessarily complete visual characters (graphemes).
    assert_eq!(view.chars().count(), 4);

    // ES: assert_eq! compara los dos argumentos; si difieren, provoca panic. Aquí documenta y comprueba el resultado esperado al ejecutar main.
    // EN: assert_eq! compares its two arguments and panics if they differ. Here it documents and checks the expected result when main runs.
    assert_eq!(middle, &[2, 3]);

    // ES: println! es una macro: ! distingue su llamada de una función. Imprime una línea; {} formatea valores, {nombre} captura un enlace y {:?} usa Debug.
    // EN: println! is a macro: ! distinguishes its call from a function. It prints a line; {} formats values, {name} captures a binding, and {:?} uses Debug.
    println!("{view}: {middle:?}");
}
