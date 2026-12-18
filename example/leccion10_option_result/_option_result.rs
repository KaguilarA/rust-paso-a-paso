// ES: Ausencias y errores — example/leccion10_option_result/_option_result.md
// EN: Missing values and errors — example/leccion10_option_result/_option_result.en.md

// ES: Result<T, E> contiene Ok(T) o Err(E); :: recorre la ruta del tipo de error en la biblioteca estándar.
// EN: Result<T, E> contains Ok(T) or Err(E); :: follows the error type’s path in the standard library.
fn double(input: &str) -> Result<u32, std::num::ParseIntError> {
    // ES: ::<u16> fija el tipo que parse intenta leer; ? extrae Ok o devuelve Err temprano desde double.
    // EN: ::<u16> sets the type parse tries to read; ? extracts Ok or returns Err early from double.
    let value = input.parse::<u16>()?;
    // ES: Convertimos u16 a u32 antes de multiplicar: incluso 65535 * 2 cabe. Ok envuelve el éxito.
    // EN: Convert u16 to u32 before multiplying: even 65535 * 2 fits. Ok wraps the success value.
    Ok(u32::from(value) * 2)
}

// ES: fn declara una función; main es el punto de entrada; () indica que no recibe parámetros; { abre su cuerpo.
// EN: fn declares a function; main is the entry point; () means no parameters; { opens its body.
fn main() {
    // ES: Solo hay un elemento, situado en el índice cero.
    // EN: There is only one element, at index zero.
    let items = ["Rust"];
    // ES: get usa un índice desde cero y devuelve Option; aquí devuelve None sin provocar panic.
    // EN: get uses a zero-based index and returns Option; here it returns None without panicking.
    match items.get(1) {
        // ES: Some contiene el valor encontrado; item lo enlaza dentro de esta rama.
        // EN: Some contains the found value; item binds it inside this arm.
        Some(item) => println!("{item}"),
        // ES: None representa ausencia explícita; no es null ni una excepción.
        // EN: None represents explicit absence; it is neither null nor an exception.
        None => println!("No item / Sin elemento"),
    }

    // ES: assert_eq! compara los dos argumentos; si difieren, provoca panic. Aquí documenta y comprueba el resultado esperado al ejecutar main.
    // EN: assert_eq! compares its two arguments and panics if they differ. Here it documents and checks the expected result when main runs.
    assert_eq!(double("21"), Ok(42));

    // ES: La entrada inválida produce Err; is_err devuelve true y assert comprueba ese resultado.
    // EN: Invalid input produces Err; is_err returns true and assert checks that result.
    assert!(double("oops").is_err());

    // ES: Tratamos explícitamente el resultado en vez de asumir que siempre es correcto.
    // EN: Handle the result explicitly instead of assuming it always succeeds.
    match double("21") {
        // ES: Si la operación tuvo éxito, extraemos e imprimimos su valor.
        // EN: If the operation succeeded, extract and print its value.
        Ok(value) => println!("{value}"),
        // ES: Si falló, extraemos e imprimimos el error para poder diagnosticarlo.
        // EN: If it failed, extract and print the error for diagnosis.
        Err(error) => println!("Error: {error}"),
    }
}
