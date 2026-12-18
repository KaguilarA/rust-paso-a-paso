# 02. Tipos de datos

[Español](../es/02_types.md) · [English](../en/02_types.md)

[¿Primera vez con Rust? Lee la lección 00](00_start_here.md). Los comentarios del ejemplo explican las instrucciones y los símbolos al usarlos.

## Qué aprenderás

Rust infiere muchos tipos. Usa anotaciones para hacer explícita una decisión. Las tuplas combinan tipos; los arrays tienen longitud fija y elementos del mismo tipo.

## Paso a paso

1. Abre el [ejemplo](../../examples/02_types.rs) y lee las operaciones de arriba abajo.
2. Antes de ejecutarlo, predice la salida y explica cada `assert`.
3. Ejecuta el comando y compara el resultado con tu predicción.
4. Modifica el ejemplo con el ejercicio y vuelve a ejecutarlo.

```sh
cargo run --example 02_types
```

```rust
// fn declara una función; main es el punto de entrada; () indica que no recibe parámetros; { abre su cuerpo.
fn main() {
    // : separa nombre y tipo; u8 admite enteros de 0 a 255.
    let age: u8 = 30;
    // f64 es un número de punto flotante de 64 bits; muchos decimales solo se representan de forma aproximada.
    let price: f64 = 9.5;
    // bool solo tiene dos valores: true y false; Rust no convierte enteros automáticamente en condiciones.
    let active: bool = true;
    // Las comillas simples delimitan un char: un valor escalar Unicode, no un String.
    let initial: char = 'R';
    // Los paréntesis y la coma construyen una tupla; aquí su tipo es (u8, bool).
    let pair = (age, active);
    // Este patrón desestructura la tupla en dos enlaces, en el mismo orden.
    let (years, enabled) = pair;
    // [i32; 3] es un array de exactamente tres enteros; los corchetes de la derecha contienen sus valores.
    let scores: [i32; 3] = [10, 20, 30];

    // assert_eq! compara los dos argumentos; si difieren, provoca panic. Aquí documenta y comprueba el resultado esperado al ejecutar main.
    assert_eq!(scores.len(), 3);
    // println! es una macro: ! distingue su llamada de una función. Imprime una línea; {} formatea valores, {nombre} captura un enlace y {:?} usa Debug.
    println!("{years} {enabled} {price} {initial}");
}
```

## Practica

Agrega un booleano y desestructura una tupla de tres elementos.

Explica con tus palabras qué cambió y qué mensaje del compilador te ayudó. No hace falta resolverlo a la primera.

[← Índice](../../README.md) · [Siguiente →](03_functions.md)
