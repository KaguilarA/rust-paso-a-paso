// ES: Tipos de datos — example/leccion2_types/_types.md
// EN: Data types — example/leccion2_types/_types.en.md

// ES: fn declara una función; main es el punto de entrada; () indica que no recibe parámetros; { abre su cuerpo.
// EN: fn declares a function; main is the entry point; () means no parameters; { opens its body.
fn main() {
    // ES: : separa nombre y tipo; u8 admite enteros de 0 a 255.
    // EN: : separates name and type; u8 holds integers from 0 to 255.
    let age: u8 = 30;
    // ES: f64 es un número de punto flotante de 64 bits; muchos decimales solo se representan de forma aproximada.
    // EN: f64 is a 64-bit floating-point number; many decimals are only represented approximately.
    let price: f64 = 9.5;
    // ES: bool solo tiene dos valores: true y false; Rust no convierte enteros automáticamente en condiciones.
    // EN: bool has only two values: true and false; Rust does not automatically turn integers into conditions.
    let active: bool = true;
    // ES: Las comillas simples delimitan un char: un valor escalar Unicode, no un String.
    // EN: Single quotes delimit a char: one Unicode scalar value, not a String.
    let initial: char = 'R';
    // ES: Los paréntesis y la coma construyen una tupla; aquí su tipo es (u8, bool).
    // EN: Parentheses and a comma construct a tuple; its type here is (u8, bool).
    let pair = (age, active);
    // ES: Este patrón desestructura la tupla en dos enlaces, en el mismo orden.
    // EN: This pattern destructures the tuple into two bindings in the same order.
    let (years, enabled) = pair;
    // ES: [i32; 3] es un array de exactamente tres enteros; los corchetes de la derecha contienen sus valores.
    // EN: [i32; 3] is an array of exactly three integers; the brackets on the right contain its values.
    let scores: [i32; 3] = [10, 20, 30];

    // ES: assert_eq! compara los dos argumentos; si difieren, provoca panic. Aquí documenta y comprueba el resultado esperado al ejecutar main.
    // EN: assert_eq! compares its two arguments and panics if they differ. Here it documents and checks the expected result when main runs.
    assert_eq!(scores.len(), 3);
    // ES: println! es una macro: ! distingue su llamada de una función. Imprime una línea; {} formatea valores, {nombre} captura un enlace y {:?} usa Debug.
    // EN: println! is a macro: ! distinguishes its call from a function. It prints a line; {} formats values, {name} captures a binding, and {:?} uses Debug.
    println!("{years} {enabled} {price} {initial}");
}
