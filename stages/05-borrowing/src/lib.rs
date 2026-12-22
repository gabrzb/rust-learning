//! Borrowing exercises. Replace each `todo!()` with your solution.
#![allow(unused_variables)] // the parameters are only used once you solve them
#![allow(clippy::ptr_arg)] // `pour` needs `String`, but Clippy only sees that once it is solved

/// Exercise 1: count the lowercase vowels in `text`.
/// `text.chars()` gives one `char` at a time in a `for`.
pub fn count_vowels(text: &str) -> usize {
    todo!()
}

/// Exercise 2: add `bonus` to every score.
pub fn add_bonus(scores: &mut [u32], bonus: u32) {
    todo!()
}

/// Exercise 3: move the contents of `from` to the end of `to`, leaving `from`
/// empty and with its memory reserved.
pub fn pour(from: &mut String, to: &mut String) {
    todo!()
}

/// Exercise 4: return the text up to the first space, or all of it if there is
/// no space. `text.as_bytes()` gives a `&[u8]`, and a space is `b' '`.
pub fn first_word(text: &str) -> &str {
    todo!()
}

/// Exercise 5: return the list without its first and last items.
/// With fewer than two items, return an empty slice.
pub fn without_ends(items: &[i32]) -> &[i32] {
    todo!()
}

/// Exercise 6: return a reference to the longest name, without copying it.
/// On a tie, the first one wins. The list always has at least one name.
pub fn longest_name(names: &[String]) -> &String {
    todo!()
}
