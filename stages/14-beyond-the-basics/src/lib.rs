//! Exercises that go beyond the basics. Replace each `todo!()` with your
//! solution.
#![allow(unused_variables)] // the parameters are only used once you solve them

/// Exercise 1: turn a title into part of an address: lowercase, with a single
/// `-` in place of each sequence of characters that aren't letters or digits,
/// and none at the ends. `" Hello, World! "` becomes `hello-world`.
///
/// Before solving, write tests in the `tests` module at the end of this file.
/// Then add an `# Examples` section here, which `cargo test` will run.
pub fn slug(title: &str) -> String {
    todo!()
}

/// Exercise 2: create a `HashMap` with `hash_map!{ "a" => 1, "b" => 2 }`.
/// Accept a comma at the end, and no items at all.
#[macro_export]
macro_rules! hash_map {
    ($($anything:tt)*) => {
        todo!()
    };
}

/// Exercise 3: the largest of one or more values, as in `max_of!(3, 8, 5)`.
/// Each expression must be evaluated only once. A macro can call itself.
#[macro_export]
macro_rules! max_of {
    ($($anything:tt)*) => {
        todo!()
    };
}

/// Exercise 4: split the slice in two at `position`, without using
/// `split_at_mut`. Panic if `position` is greater than the length: a safe
/// function can't trust whoever calls it.
pub fn split_mut<T>(items: &mut [T], position: usize) -> (&mut [T], &mut [T]) {
    todo!()
}

/// Exercise 5: measure a text with `strlen`, from C, which counts the bytes up
/// to the first zero. Return `None` if there is a zero inside the text, since
/// the answer would be wrong. `std::ffi::CString::new` checks this and adds
/// the zero at the end.
pub fn c_length(text: &str) -> Option<usize> {
    #[allow(dead_code)] // remove after solving
    unsafe extern "C" {
        fn strlen(text: *const std::ffi::c_char) -> usize;
    }

    todo!()
}

#[cfg(test)]
mod tests {
    // Your tests for `slug` go here.
}
