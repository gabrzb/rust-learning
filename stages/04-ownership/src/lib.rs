//! Ownership exercises. Replace each `todo!()` with your solution.
#![allow(unused_variables)] // the parameters are only used once you solve them

pub mod support;

use support::Resource;

/// Exercise 1: return two `String`s with the same content as `text`.
/// A single `clone` is enough.
pub fn duplicate(text: String) -> (String, String) {
    todo!()
}

/// Exercise 2: return the `String` with more bytes. On a tie, return `a`.
/// Don't use `clone`.
pub fn longest(a: String, b: String) -> String {
    todo!()
}

/// Exercise 3: swap the pair without copying the text.
pub fn swap(pair: (String, String)) -> (String, String) {
    todo!()
}

/// Exercise 4: append `suffix` to `base` and return the result.
/// Reuse the memory `base` already has: `format!` creates another `String`.
pub fn complete(base: String, suffix: String) -> String {
    todo!()
}

/// Exercise 5: drop `first`, then `second`, then `third`.
/// If you write nothing, the order is the reverse.
pub fn drop_in_order(first: Resource, second: Resource, third: Resource) {
    todo!()
}
