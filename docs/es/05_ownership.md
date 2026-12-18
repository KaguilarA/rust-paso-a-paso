# 05. Ownership y movimientos

[Español](../es/05_ownership.md) · [English](../en/05_ownership.md)

[¿Primera vez con Rust? Lee la lección 00](00_start_here.md). Los comentarios del ejemplo explican las instrucciones y los símbolos al usarlos.

## Qué aprenderás

Cada valor tiene un propietario. Asignar un `String` a otro enlace mueve su propiedad; el enlace anterior deja de poder usarse. `clone` copia los datos explícitamente. Tipos como `i32` implementan `Copy`.

## Paso a paso

1. Abre el [ejemplo](../../examples/05_ownership.rs) y lee las operaciones de arriba abajo.
2. Antes de ejecutarlo, predice la salida y explica cada `assert`.
3. Ejecuta el comando y compara el resultado con tu predicción.
4. Modifica el ejemplo con el ejercicio y vuelve a ejecutarlo.

```sh
cargo run --example 05_ownership
```

```rust
// fn declara una función; main es el punto de entrada; () indica que no recibe parámetros; { abre su cuerpo.
fn main() {
    // String posee texto que puede crecer; :: accede a from, una función asociada que crea el valor.
    let original = String::from("Rust");
    // Se mueve la propiedad del String; original ya no puede usarse. El contenido no se clona.
    let moved = original;
    // println!("{original}"); // E0382: value moved / valor movido
    // . llama a un método; clone crea otra copia del texto con propiedad independiente.
    let cloned = moved.clone();
    // Este entero es i32 e implementa Copy, a diferencia de String.
    let number = 42;
    // Copy permite conservar ambos enlaces utilizables después de esta asignación.
    let copied = number;
    // assert_eq! compara los dos argumentos; si difieren, provoca panic. Aquí documenta y comprueba el resultado esperado al ejecutar main.
    assert_eq!(moved, cloned);
    // println! es una macro: ! distingue su llamada de una función. Imprime una línea; {} formatea valores, {nombre} captura un enlace y {:?} usa Debug.
    println!("{moved}, {cloned}, {number}, {copied}");
}
```

## Practica

Intenta imprimir `original` después del movimiento, lee el error y luego usa `clone` antes del movimiento.

Explica con tus palabras qué cambió y qué mensaje del compilador te ayudó. No hace falta resolverlo a la primera.

[← Índice](../../README.md) · [Siguiente →](06_borrowing.md)
