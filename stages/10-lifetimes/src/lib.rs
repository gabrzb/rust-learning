//! Lifetime exercises. Replace each `todo!()` with your solution.
#![allow(unused_variables)] // the parameters are only used once you solve them

/// Exercise 1: return the longest line, in bytes. On a tie, the first one wins.
/// For an empty text, return an empty text. Elision takes care of the signature.
pub fn longest_line(text: &str) -> &str {
    todo!()
}

/// Exercise 2: return what is between `open` and `close`, or `None` if one of
/// them is missing. `close` only counts after `open`. For `"a [b] c"`, `[` and
/// `]`, return `"b"`.
pub fn between<'a>(text: &'a str, open: &str, close: &str) -> Option<&'a str> {
    todo!()
}

/// Exercise 3: split `key = value` at the first `=`, without the spaces around
/// each side. Without `=`, the value is empty.
#[derive(Debug, PartialEq)]
pub struct Entry<'a> {
    pub key: &'a str,
    pub value: &'a str,
}

impl<'a> Entry<'a> {
    pub fn parse(line: &'a str) -> Self {
        todo!()
    }
}

/// Exercise 4: return the name of the user with this id, or `default`.
/// Why do both `users` and `default` need `'a`, but not `id`?
pub fn name_or<'a>(users: &'a [(u32, String)], id: &u32, default: &'a str) -> &'a str {
    todo!()
}

/// Exercise 5: hand out the words of a text, one per call. After the last one,
/// return `None`. Store in `rest` what hasn't been read yet.
pub struct Words<'a> {
    #[allow(dead_code)] // remove after solving
    rest: &'a str,
}

impl<'a> Words<'a> {
    pub fn new(text: &'a str) -> Self {
        Self { rest: text }
    }

    pub fn next_word(&mut self) -> Option<&'a str> {
        todo!()
    }
}
