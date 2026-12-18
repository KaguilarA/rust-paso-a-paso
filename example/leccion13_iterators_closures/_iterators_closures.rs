// ES: Iteradores y closures — example/leccion13_iterators_closures/_iterators_closures.md
// EN: Iterators and closures — example/leccion13_iterators_closures/_iterators_closures.en.md

// ES: fn declara una función; main es el punto de entrada; () indica que no recibe parámetros; { abre su cuerpo.
// EN: fn declares a function; main is the entry point; () means no parameters; { opens its body.
fn main() {
    // ES: Este array es la fuente de valores de la cadena de iteradores.
    // EN: This array is the source of values for the iterator chain.
    let numbers = [1, 2, 3, 4, 5];
    // ES: La closure de map capturará factor mediante un préstamo compartido.
    // EN: The map closure captures factor through a shared borrow.
    let factor = 3;
    // ES: La anotación indica a collect qué colección construir al final de la cadena.
    // EN: The annotation tells collect which collection to build at the end of the chain.
    let result: Vec<i32> = numbers
        // ES: iter crea un iterador de referencias &i32; aún no recorre todo el array.
        // EN: iter creates an iterator over &i32 references; it does not traverse the whole array yet.
        .iter()
        // ES: copied transforma cada &i32 en i32 porque i32 implementa Copy.
        // EN: copied turns each &i32 into i32 because i32 implements Copy.
        .copied()
        // ES: |number| declara una closure; % calcula el resto; filter conserva los pares. Su predicado recibe &i32.
        // EN: |number| declares a closure; % computes the remainder; filter keeps even values. Its predicate receives &i32.
        .filter(|number| number % 2 == 0)
        // ES: map transforma cada i32 usando la closure y el factor capturado del entorno.
        // EN: map transforms each i32 using the closure and factor captured from the environment.
        .map(|number| number * factor)
        // ES: collect consume el iterador: ahora se ejecutan filter y map y se construye el Vec.
        // EN: collect consumes the iterator: filter and map now run and build the Vec.
        .collect();

    // ES: assert_eq! compara los dos argumentos; si difieren, provoca panic. Aquí documenta y comprueba el resultado esperado al ejecutar main.
    // EN: assert_eq! compares its two arguments and panics if they differ. Here it documents and checks the expected result when main runs.
    assert_eq!(result, vec![6, 12]);

    // ES: println! es una macro: ! distingue su llamada de una función. Imprime una línea; {} formatea valores, {nombre} captura un enlace y {:?} usa Debug.
    // EN: println! is a macro: ! distinguishes its call from a function. It prints a line; {} formats values, {name} captures a binding, and {:?} uses Debug.
    println!("{result:?}");
}
