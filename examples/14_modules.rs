// ES: Módulos y visibilidad — docs/es/14_modules.md
// EN: Modules and visibility — docs/en/14_modules.md

mod learning {
    pub fn greeting(name: &str) -> String {
        format!("{} {name}", prefix())
    }
    fn prefix() -> &'static str {
        "Hello / Hola"
    }
}
use learning::greeting;
fn main() {
    assert_eq!(greeting("Rust"), "Hello / Hola Rust");
    println!("{}", greeting("Rust"));
}
