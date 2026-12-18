// ES: Iteradores y closures — docs/es/13_iterators_closures.md
// EN: Iterators and closures — docs/en/13_iterators_closures.md

fn main() {
    let numbers = [1, 2, 3, 4, 5];
    let factor = 3;
    let result: Vec<i32> = numbers
        .iter()
        .copied()
        .filter(|number| number % 2 == 0)
        .map(|number| number * factor)
        .collect();
    assert_eq!(result, vec![6, 12]);
    println!("{result:?}");
}
