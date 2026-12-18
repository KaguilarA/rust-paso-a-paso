# 07. Strings y slices

[Español](../es/07_strings_slices.md) · [English](../en/07_strings_slices.md)

[¿Primera vez con Rust? Lee la lección 00](00_start_here.md). Los comentarios del ejemplo explican las instrucciones y los símbolos al usarlos.

## Qué aprenderás

`String` posee texto UTF-8 y puede crecer. `&str` es una vista de texto prestada. `&[T]` es una vista de una secuencia. `len()` cuenta bytes en texto; un índice de corte debe estar en un límite UTF-8 válido.

## Paso a paso

1. Abre el [ejemplo](../../examples/07_strings_slices.rs) y lee las operaciones de arriba abajo.
2. Antes de ejecutarlo, predice la salida y explica cada `assert`.
3. Ejecuta el comando y compara el resultado con tu predicción.
4. Modifica el ejemplo con el ejercicio y vuelve a ejecutarlo.

```sh
cargo run --example 07_strings_slices
```

```rust
// fn declara una función; main es el punto de entrada; () indica que no recibe parámetros; { abre su cuerpo.
fn main() {
    // En UTF-8, é ocupa dos bytes; el texto completo tiene cinco bytes y cuatro valores char.
    let text = String::from("café");
    // Una vista prestada no copia el texto y no puede sobrevivir al String al que apunta.
    let view: &str = &text;
    // El array tiene cuatro elementos; sus índices son 0, 1, 2 y 3.
    let numbers = [1, 2, 3, 4];
    // &[i32] es un slice prestado; 1..3 incluye los índices 1 y 2, no el 3.
    let middle: &[i32] = &numbers[1..3];
    // assert_eq! compara los dos argumentos; si difieren, provoca panic. Aquí documenta y comprueba el resultado esperado al ejecutar main.
    assert_eq!(view.len(), 5);
    // chars recorre valores escalares Unicode; no necesariamente caracteres visuales completos (grafemas).
    assert_eq!(view.chars().count(), 4);
    // assert_eq! compara los dos argumentos; si difieren, provoca panic. Aquí documenta y comprueba el resultado esperado al ejecutar main.
    assert_eq!(middle, &[2, 3]);
    // println! es una macro: ! distingue su llamada de una función. Imprime una línea; {} formatea valores, {nombre} captura un enlace y {:?} usa Debug.
    println!("{view}: {middle:?}");
}
```

## Practica

Compara bytes y caracteres de "café". Evita cortar dentro de la é.

Explica con tus palabras qué cambió y qué mensaje del compilador te ayudó. No hace falta resolverlo a la primera.

[← Índice](../../README.md) · [Siguiente →](08_data_models.md)
