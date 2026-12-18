// ES: Enums y pattern matching — docs/es/09_enums_match.md
// EN: Enums and pattern matching — docs/en/09_enums_match.md

enum Status {
    Pending,
    InProgress(u8),
    Done,
}
fn describe(status: Status) -> String {
    match status {
        Status::Pending => "pending".to_owned(),
        Status::InProgress(percent) => format!("{percent}%"),
        Status::Done => "done".to_owned(),
    }
}
fn main() {
    assert_eq!(describe(Status::Pending), "pending");
    assert_eq!(describe(Status::Done), "done");
    println!("{}", describe(Status::InProgress(50)));
}
