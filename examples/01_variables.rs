// ES: Variables y mutabilidad — docs/es/01_variables.md
// EN: Variables and mutability — docs/en/01_variables.md

const LIMIT: u32 = 10;
fn main() {
    let mut count = 1;
    count += 1;
    let label = "Rust";
    let label = label.len();
    assert_eq!(count, 2);
    println!("count={count}, length={label}, limit={LIMIT}");
}
