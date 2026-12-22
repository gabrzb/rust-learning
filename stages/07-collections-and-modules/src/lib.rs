//! Exercises on collections and modules. Replace each `todo!()` with your
//! solution.
#![allow(unused_variables)] // the parameters are only used once you solve them

mod inventory;

pub use inventory::Inventory;

use std::collections::HashMap;

/// Exercise 1: return the numbers without repetition, in the order in which
/// each one first appeared.
pub fn unique(numbers: &[i32]) -> Vec<i32> {
    todo!()
}

/// Exercise 2: count how many times each word appears, ignoring the
/// difference between upper and lower case. Words are separated by spaces.
pub fn word_count(text: &str) -> HashMap<String, usize> {
    todo!()
}

/// Exercise 3: return the most frequent number. On a tie, the smallest one
/// wins. With an empty list, return `None`.
pub fn most_frequent(numbers: &[i32]) -> Option<i32> {
    todo!()
}

/// Exercise 4: return the first `max` characters of `text`, without copying it
/// and without panicking, whatever the language.
pub fn truncate(text: &str, max: usize) -> &str {
    todo!()
}

/// Exercise 5: group the words by their number of characters, keeping the
/// original order inside each group.
pub fn group_by_length(words: &[&str]) -> HashMap<usize, Vec<String>> {
    todo!()
}
