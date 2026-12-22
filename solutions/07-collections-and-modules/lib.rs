//! Solutions for stage 7.

mod inventory;

pub use inventory::Inventory;

use std::collections::{HashMap, HashSet};

// `unique.contains(&n)` also works, but goes through the whole list for each
// number. The `HashSet` answers right away.
pub fn unique(numbers: &[i32]) -> Vec<i32> {
    let mut seen = HashSet::new();
    let mut unique = Vec::new();
    for &n in numbers {
        if seen.insert(n) {
            unique.push(n);
        }
    }
    unique
}

pub fn word_count(text: &str) -> HashMap<String, usize> {
    let mut count = HashMap::new();
    for word in text.split_whitespace() {
        *count.entry(word.to_lowercase()).or_insert(0) += 1;
    }
    count
}

// The order of a `HashMap` changes on each run, so the tie has to be decided
// explicitly.
pub fn most_frequent(numbers: &[i32]) -> Option<i32> {
    let mut count = HashMap::new();
    for &n in numbers {
        *count.entry(n).or_insert(0) += 1;
    }

    let mut best: Option<(i32, i32)> = None;
    for (n, times) in count {
        let wins = match best {
            None => true,
            Some((best_n, best_times)) => times > best_times || (times == best_times && n < best_n),
        };
        if wins {
            best = Some((n, times));
        }
    }
    best.map(|(n, _)| n)
}

// The character at position `max` is the first one left out. The byte where it
// starts is where the cut goes.
pub fn truncate(text: &str, max: usize) -> &str {
    match text.char_indices().nth(max) {
        Some((end, _)) => &text[..end],
        None => text,
    }
}

pub fn group_by_length(words: &[&str]) -> HashMap<usize, Vec<String>> {
    let mut groups: HashMap<usize, Vec<String>> = HashMap::new();
    for word in words {
        groups
            .entry(word.chars().count())
            .or_default()
            .push(word.to_string());
    }
    groups
}
