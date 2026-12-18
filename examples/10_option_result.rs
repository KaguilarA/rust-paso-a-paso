// ES: Ausencias y errores — docs/es/10_option_result.md
// EN: Missing values and errors — docs/en/10_option_result.md

fn double(input: &str) -> Result<u32, std::num::ParseIntError> {
    let value = input.parse::<u16>()?;
    Ok(u32::from(value) * 2)
}
fn main() {
    let items = ["Rust"];
    match items.get(1) {
        Some(item) => println!("{item}"),
        None => println!("No item / Sin elemento"),
    }
    assert_eq!(double("21"), Ok(42));
    assert!(double("oops").is_err());
    match double("21") {
        Ok(value) => println!("{value}"),
        Err(error) => println!("Error: {error}"),
    }
}
