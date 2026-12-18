// ES: Condiciones y bucles — docs/es/04_control_flow.md
// EN: Conditions and loops — docs/en/04_control_flow.md

fn main() {
    let mut sum = 0;
    for number in 1..=5 {
        sum += number;
    }
    let label = if sum > 10 { "large" } else { "small" };
    let mut remaining = 2;
    while remaining > 0 {
        remaining -= 1;
    }
    let mut attempts = 0;
    let answer = loop {
        attempts += 1;
        if attempts == 2 {
            break sum * attempts;
        }
    };
    assert_eq!(answer, 30);
    println!("{sum}: {label}, remaining={remaining}");
}
