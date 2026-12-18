// ES: Pruebas unitarias — docs/es/16_testing.md
// EN: Unit tests — docs/en/16_testing.md

fn valid_title(title: &str) -> bool {
    !title.trim().is_empty()
}
fn main() {
    assert!(valid_title("Learn Rust"));
    println!("Run / Ejecuta: cargo test --example 16_testing");
}
#[cfg(test)]
mod tests {
    use super::valid_title;
    #[test]
    fn accepts_a_title() {
        assert!(valid_title("Rust"));
    }
    #[test]
    fn rejects_empty_title() {
        assert!(!valid_title(""));
    }
}
