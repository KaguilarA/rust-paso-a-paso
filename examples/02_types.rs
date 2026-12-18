// ES: Tipos de datos — docs/es/02_types.md
// EN: Data types — docs/en/02_types.md

fn main() {
    let age: u8 = 30;
    let price: f64 = 9.5;
    let active: bool = true;
    let initial: char = 'R';
    let pair = (age, active);
    let (years, enabled) = pair;
    let scores: [i32; 3] = [10, 20, 30];
    assert_eq!(scores.len(), 3);
    println!("{years} {enabled} {price} {initial}");
}
