// ES: Strings y slices — docs/es/07_strings_slices.md
// EN: Strings and slices — docs/en/07_strings_slices.md

fn main() {
    let text = String::from("café");
    let view: &str = &text;
    let numbers = [1, 2, 3, 4];
    let middle: &[i32] = &numbers[1..3];
    assert_eq!(view.len(), 5);
    assert_eq!(view.chars().count(), 4);
    assert_eq!(middle, &[2, 3]);
    println!("{view}: {middle:?}");
}
