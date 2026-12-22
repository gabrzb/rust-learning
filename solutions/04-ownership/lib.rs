//! Solutions for stage 4.

pub mod support;

use support::Resource;

// `text` must still be valid when it is cloned, so the clone comes before the
// move. The compiler rejects `(text, text.clone())`: tuples are built from
// left to right.
pub fn duplicate(text: String) -> (String, String) {
    (text.clone(), text)
}

// `len` only looks at both. The move happens in the chosen branch, and the
// other string is dropped when the function ends.
pub fn longest(a: String, b: String) -> String {
    if b.len() > a.len() { b } else { a }
}

// Taking the tuple apart moves each field into a variable.
// `(pair.1, pair.0)` works too.
pub fn swap(pair: (String, String)) -> (String, String) {
    let (a, b) = pair;
    (b, a)
}

// Owning `base` lets you declare it `mut`, even if the caller didn't.
// The `&` borrows `suffix`, which is the subject of stage 5.
// `base + &suffix` does the same.
pub fn complete(mut base: String, suffix: String) -> String {
    base.push_str(&suffix);
    base
}

// Parameters follow the same rule as variables: the last one is dropped first.
// The explicit `drop` of `third` is optional.
pub fn drop_in_order(first: Resource, second: Resource, third: Resource) {
    drop(first);
    drop(second);
    drop(third);
}
