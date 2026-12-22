use std::collections::{BTreeMap, HashMap, HashSet};

fn main() {
    let text = "to be or not to be";

    let mut count = HashMap::new();
    for word in text.split_whitespace() {
        *count.entry(word).or_insert(0) += 1;
    }
    // Run it more than once: the order changes.
    println!("HashMap:  {count:?}");

    let sorted: BTreeMap<_, _> = count.into_iter().collect();
    println!("BTreeMap: {sorted:?}");

    let mut seen = HashSet::new();
    for word in text.split_whitespace() {
        if !seen.insert(word) {
            println!("repeated: {word}");
        }
    }
}
