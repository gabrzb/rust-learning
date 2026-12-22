//! Solutions for stage 5.

pub fn count_vowels(text: &str) -> usize {
    let mut count = 0;
    for c in text.chars() {
        if "aeiou".contains(c) {
            count += 1;
        }
    }
    count
}

// Going through a `&mut [u32]` gives a `&mut u32` for each item.
pub fn add_bonus(scores: &mut [u32], bonus: u32) {
    for score in scores {
        *score += bonus;
    }
}

// `push_str` borrows `from` only while it copies, so `clear` can borrow it
// again right after. `to.push_str(&from.clone())` would copy the text twice.
pub fn pour(from: &mut String, to: &mut String) {
    to.push_str(from);
    from.clear();
}

// Cutting here never splits a character: in UTF-8, the byte of a space never
// shows up inside another character.
pub fn first_word(text: &str) -> &str {
    let bytes = text.as_bytes();
    for i in 0..bytes.len() {
        if bytes[i] == b' ' {
            return &text[..i];
        }
    }
    text
}

// `&[]` is a literal inside the program, so it can be returned.
pub fn without_ends(items: &[i32]) -> &[i32] {
    if items.len() < 2 {
        return &[];
    }
    &items[1..items.len() - 1]
}

// `longest` changes which name it points to. The names stay where they are.
pub fn longest_name(names: &[String]) -> &String {
    let mut longest = &names[0];
    for name in names {
        if name.len() > longest.len() {
            longest = name;
        }
    }
    longest
}
