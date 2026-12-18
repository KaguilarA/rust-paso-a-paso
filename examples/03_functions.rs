// ES: Funciones y expresiones — docs/es/03_functions.md
// EN: Functions and expressions — docs/en/03_functions.md

fn add(left: i32, right: i32) -> i32 {
    left + right
}
fn main() {
    let total = add(2, 3);
    assert_eq!(total, 5);
    println!("2 + 3 = {total}");
}
