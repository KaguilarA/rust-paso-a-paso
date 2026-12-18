// ES: Ownership y movimientos — docs/es/05_ownership.md
// EN: Ownership and moves — docs/en/05_ownership.md

fn main() {
    let original = String::from("Rust");
    let moved = original;
    // println!("{original}"); // E0382: value moved / valor movido
    let cloned = moved.clone();
    let number = 42;
    let copied = number;
    assert_eq!(moved, cloned);
    println!("{moved}, {cloned}, {number}, {copied}");
}
