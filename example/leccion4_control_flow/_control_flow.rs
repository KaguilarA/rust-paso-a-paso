// ES: Condiciones y bucles — example/leccion4_control_flow/_control_flow.md
// EN: Conditions and loops — example/leccion4_control_flow/_control_flow.en.md

// ES: fn declara una función; main es el punto de entrada; () indica que no recibe parámetros; { abre su cuerpo.
// EN: fn declares a function; main is the entry point; () means no parameters; { opens its body.
fn main() {
    // ES: Acumulador mutable: irá guardando la suma durante el recorrido.
    // EN: Mutable accumulator: it stores the running sum during iteration.
    let mut sum = 0;

    // ES: for recorre cada valor del rango; ..= incluye el extremo 5, mientras que .. lo excluiría.
    // EN: for visits each value in the range; ..= includes the endpoint 5, whereas .. would exclude it.
    for number in 1..=5 {
        // ES: En cada vuelta agregamos el valor actual al acumulador; al terminar será 15.
        // EN: Each iteration adds the current value to the accumulator; the final total is 15.
        sum += number;
    }

    // ES: if es una expresión; ambas ramas devuelven &str. > compara y produce un bool.
    // EN: if is an expression; both branches return &str. > compares and produces a bool.
    let label = if sum > 10 { "large" } else { "small" };
    // ES: Este contador debe poder cambiar para que la condición de while llegue a ser falsa.
    // EN: This counter must change so the while condition eventually becomes false.
    let mut remaining = 2;

    // ES: while vuelve a evaluar el bool antes de cada vuelta; con cero deja de entrar.
    // EN: while evaluates the bool before each iteration; it stops entering when the count is zero.
    while remaining > 0 {
        // ES: -= resta y reasigna; sin este avance el bucle no terminaría.
        // EN: -= subtracts and reassigns; without this progress the loop would not terminate.
        remaining -= 1;
    }

    // ES: Contamos vueltas para mostrar un loop que termina mediante break.
    // EN: Count iterations to demonstrate a loop that terminates through break.
    let mut attempts = 0;

    // ES: loop repite sin condición propia; su valor será el que entreguemos a break.
    // EN: loop repeats without its own condition; its value is what we pass to break.
    let answer = loop {
        // ES: Avanzamos una vuelta antes de comprobar la condición de salida.
        // EN: Advance one iteration before checking the exit condition.
        attempts += 1;
        // ES: == compara igualdad; = asigna. Esta rama se ejecuta en la segunda vuelta.
        // EN: == compares equality; = assigns. This branch runs on the second iteration.
        if attempts == 2 {
            // ES: break sale del loop y entrega 15 * 2 como valor de la expresión loop.
            // EN: break exits the loop and supplies 15 * 2 as the value of the loop expression.
            break sum * attempts;
        }
    };

    // ES: assert_eq! compara los dos argumentos; si difieren, provoca panic. Aquí documenta y comprueba el resultado esperado al ejecutar main.
    // EN: assert_eq! compares its two arguments and panics if they differ. Here it documents and checks the expected result when main runs.
    assert_eq!(answer, 30);

    // ES: println! es una macro: ! distingue su llamada de una función. Imprime una línea; {} formatea valores, {nombre} captura un enlace y {:?} usa Debug.
    // EN: println! is a macro: ! distinguishes its call from a function. It prints a line; {} formats values, {name} captures a binding, and {:?} uses Debug.
    println!("{sum}: {label}, remaining={remaining}");
}
