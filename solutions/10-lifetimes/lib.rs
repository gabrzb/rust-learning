//! Solutions for stage 10.

pub fn longest_line(text: &str) -> &str {
    let mut longest = "";
    for line in text.lines() {
        if line.len() > longest.len() {
            longest = line;
        }
    }
    longest
}

// `open` and `close` are only used for searching. The result always points
// into `text`, so only it gets `'a`.
pub fn between<'a>(text: &'a str, open: &str, close: &str) -> Option<&'a str> {
    let (_, rest) = text.split_once(open)?;
    let (inside, _) = rest.split_once(close)?;
    Some(inside)
}

#[derive(Debug, PartialEq)]
pub struct Entry<'a> {
    pub key: &'a str,
    pub value: &'a str,
}

impl<'a> Entry<'a> {
    pub fn parse(line: &'a str) -> Self {
        let (key, value) = line.split_once('=').unwrap_or((line, ""));
        Self {
            key: key.trim(),
            value: value.trim(),
        }
    }
}

// The result may come from `users` or from `default`, so both are related to
// it. `id` is only compared.
pub fn name_or<'a>(users: &'a [(u32, String)], id: &u32, default: &'a str) -> &'a str {
    for (user_id, name) in users {
        if user_id == id {
            return name;
        }
    }
    default
}

pub struct Words<'a> {
    rest: &'a str,
}

// With `Option<&str>`, elision would tie the word to `&mut self`, and you
// couldn't ask for the next one while still holding the previous one.
impl<'a> Words<'a> {
    pub fn new(text: &'a str) -> Self {
        Self { rest: text }
    }

    pub fn next_word(&mut self) -> Option<&'a str> {
        let text = self.rest.trim_start();
        if text.is_empty() {
            return None;
        }

        let end = text.find(char::is_whitespace).unwrap_or(text.len());
        let (word, rest) = text.split_at(end);
        self.rest = rest;
        Some(word)
    }
}
