#![allow(unused_variables)] // the parameters are only used once you solve them

/// A line that contains the pattern.
#[derive(Debug, PartialEq)]
pub struct Match<'a> {
    /// Position in the text, starting from 1.
    pub number: usize,
    pub line: &'a str,
}

/// Find the lines of `text` that contain `pattern`.
pub fn search<'a>(pattern: &str, text: &'a str, ignore_case: bool) -> Vec<Match<'a>> {
    todo!()
}
