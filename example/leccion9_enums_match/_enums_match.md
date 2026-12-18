# 09. Enums y pattern matching

[Español](_enums_match.md) · [English](_enums_match.en.md)

[¿Primera vez con Rust? Lee la lección 00](../../docs/es/00_start_here.md). Los comentarios del ejemplo explican las instrucciones y los símbolos al usarlos.

[Guía para ejecutar las lecciones](../../GUIA_EJECUCION.md)

## Qué enseña exactamente este archivo

Este archivo es una lección de Rust: cada operación del ejemplo corresponde a un objetivo observable.

| Sintaxis o bloque | Lo que debes poder explicar o demostrar |
| --- | --- |
| `enum Status` | Representar alternativas de estado con un tipo propio. |
| `InProgress(u8)` | Asociar datos a una variante y distinguir tipo de validación del dominio. |
| `match; =>` | Cubrir todas las variantes y devolver un String en cada rama. |
| `InProgress(percent)` | Extraer el dato de la variante mediante un patrón. |

Para enseñar: pide que se lea el código en orden, se prediga su resultado y se explique el ejercicio sin copiar los comentarios. El código fuente y esta guía forman una sola lección.

## Qué aprenderás

Un `enum` expresa alternativas y cada variante puede contener datos diferentes. `match` debe cubrir todas las posibilidades. Este modelo evita estados que no tienen sentido.

## Paso a paso

1. Abre el [ejemplo](_enums_match.rs) y lee las operaciones de arriba abajo.
2. Antes de ejecutarlo, predice la salida y explica cada `assert`.
3. Ejecuta el comando y compara el resultado con tu predicción.
4. Modifica el ejemplo con el ejercicio y vuelve a ejecutarlo.

```sh
cargo run --example leccion9_enums_match
```

```rust
// enum define variantes alternativas; un valor solo pertenece a una variante a la vez.
enum Status {
    // Variante sin datos: representa una tarea pendiente.
    Pending,
    // Esta variante transporta un u8; el tipo permite 0..=255, no valida automáticamente un porcentaje 0..=100.
    InProgress(u8),
    // Otra variante sin datos: representa una tarea terminada.
    Done,
}

// Recibe Status por valor: esta llamada toma su propiedad, ya que no implementamos Copy.
fn describe(status: Status) -> String {
    // match inspecciona la variante; el compilador exige cubrir todas las posibilidades.
    match status {
        // :: selecciona la variante; => separa patrón y resultado de esta rama.
        Status::Pending => "pending".to_owned(),
        // El patrón extrae el dato interno en percent; la rama produce un String.
        Status::InProgress(percent) => format!("{percent}%"),
        // Todas las ramas producen el mismo tipo, String, para que match tenga un tipo único.
        Status::Done => "done".to_owned(),
    }
}

// fn declara una función; main es el punto de entrada; () indica que no recibe parámetros; { abre su cuerpo.
fn main() {
    // assert_eq! compara los dos argumentos; si difieren, provoca panic. Aquí documenta y comprueba el resultado esperado al ejecutar main.
    assert_eq!(describe(Status::Pending), "pending");

    // assert_eq! compara los dos argumentos; si difieren, provoca panic. Aquí documenta y comprueba el resultado esperado al ejecutar main.
    assert_eq!(describe(Status::Done), "done");

    // println! es una macro: ! distingue su llamada de una función. Imprime una línea; {} formatea valores, {nombre} captura un enlace y {:?} usa Debug.
    println!("{}", describe(Status::InProgress(50)));
}
```

## Practica

Agrega una variante `Cancelled` y actualiza el match.

Explica con tus palabras qué cambió y qué mensaje del compilador te ayudó. No hace falta resolverlo a la primera.

[← Índice](../../README.md) · [Siguiente →](../leccion10_option_result/_option_result.md)
