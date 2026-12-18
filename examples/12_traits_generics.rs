// ES: Traits y genéricos — docs/es/12_traits_generics.md
// EN: Traits and generics — docs/en/12_traits_generics.md

trait Summary {
    fn summary(&self) -> String;
}
struct Lesson {
    title: String,
}
impl Summary for Lesson {
    fn summary(&self) -> String {
        format!("Lesson: {}", self.title)
    }
}
fn display<T: Summary>(item: &T) {
    println!("{}", item.summary());
}
fn main() {
    let lesson = Lesson {
        title: "Traits".to_owned(),
    };
    assert_eq!(lesson.summary(), "Lesson: Traits");
    display(&lesson);
}
