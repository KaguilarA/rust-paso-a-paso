// ES: Colecciones — docs/es/11_collections.md
// EN: Collections — docs/en/11_collections.md

use std::collections::HashMap;
fn main() {
    let mut topics = vec!["variables", "functions"];
    topics.push("ownership");
    let mut counts = HashMap::new();
    for topic in &topics {
        *counts.entry(*topic).or_insert(0) += 1;
    }
    assert_eq!(counts.get("ownership"), Some(&1));
    println!("{topics:?}");
}
