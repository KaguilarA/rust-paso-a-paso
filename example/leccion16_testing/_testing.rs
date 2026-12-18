// ES: Pruebas unitarias — example/leccion16_testing/_testing.md
// EN: Unit tests — example/leccion16_testing/_testing.en.md

// ES: Una función pequeña y sin efectos secundarios resulta fácil de comprobar con entradas conocidas.
// EN: A small function without side effects is easy to check with known inputs.
fn valid_title(title: &str) -> bool {
    // ES: trim ignora espacios de los extremos; is_empty comprueba vacío; ! niega el bool. El resultado se devuelve sin ;.
    // EN: trim ignores surrounding whitespace; is_empty checks emptiness; ! negates the bool. No ; returns the result.
    !title.trim().is_empty()
}

// ES: fn declara una función; main es el punto de entrada; () indica que no recibe parámetros; { abre su cuerpo.
// EN: fn declares a function; main is the entry point; () means no parameters; { opens its body.
fn main() {
    // ES: assert! exige una expresión booleana verdadera; si es falsa provoca panic y señala una expectativa incumplida.
    // EN: assert! requires a true boolean expression; false causes a panic and identifies an unmet expectation.
    assert!(valid_title("Learn Rust"));

    // ES: println! es una macro: ! distingue su llamada de una función. Imprime una línea; {} formatea valores, {nombre} captura un enlace y {:?} usa Debug.
    // EN: println! is a macro: ! distinguishes its call from a function. It prints a line; {} formats values, {name} captures a binding, and {:?} uses Debug.
    println!("Run / Ejecuta: cargo test --example leccion16_testing");
}

// ES: Compilación condicional: este módulo solo se incluye al compilar pruebas.
// EN: Conditional compilation: include this module only when compiling tests.
#[cfg(test)]
// ES: Agrupamos las pruebas en un módulo separado del código que usan los ejemplos.
// EN: Group tests in a module separate from the example’s regular code.
mod tests {
    // ES: super apunta al módulo padre; importamos allí la función que queremos probar.
    // EN: super refers to the parent module; import the function we want to test from there.
    use super::valid_title;

    // ES: Este atributo registra la siguiente función como prueba para cargo test.
    // EN: This attribute registers the next function as a test for cargo test.
    #[test]
    // ES: El nombre expresa el comportamiento esperado para una entrada válida.
    // EN: The name expresses expected behavior for a valid input.
    fn accepts_a_title() {
        // ES: assert! exige una expresión booleana verdadera; si es falsa provoca panic y señala una expectativa incumplida.
        // EN: assert! requires a true boolean expression; false causes a panic and identifies an unmet expectation.
        assert!(valid_title("Rust"));
    }

    // ES: Este atributo registra la siguiente función como prueba para cargo test.
    // EN: This attribute registers the next function as a test for cargo test.
    #[test]
    // ES: Probamos también el límite de una cadena vacía, no solo el caso correcto.
    // EN: Also test the boundary of an empty string, not just the successful case.
    fn rejects_empty_title() {
        // ES: La entrada vacía debe devolver false; ! lo invierte para que assert reciba true.
        // EN: Empty input must return false; ! inverts it so assert receives true.
        assert!(!valid_title(""));
    }
}
