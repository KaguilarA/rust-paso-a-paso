// ES: Lifetimes de referencias — docs/es/15_lifetimes.md
// EN: Reference lifetimes — docs/en/15_lifetimes.md

fn longer<'a>(left: &'a str, right: &'a str) -> &'a str {
    if left.len() >= right.len() {
        left
    } else {
        right
    }
}
fn main() {
    let first = String::from("Rust");
    let second = String::from("ownership");
    let result = longer(&first, &second);
    assert_eq!(result, "ownership");
    println!("{result}");
}
