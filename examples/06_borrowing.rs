// ES: Referencias y préstamos — docs/es/06_borrowing.md
// EN: References and borrowing — docs/en/06_borrowing.md

fn byte_length(text: &str) -> usize {
    text.len()
}
fn append_mark(text: &mut String) {
    text.push('!');
}
fn main() {
    let mut text = String::from("Rust");
    assert_eq!(byte_length(&text), 4);
    append_mark(&mut text);
    println!("{text}");
}
