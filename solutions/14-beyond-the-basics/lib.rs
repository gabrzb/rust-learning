//! Solutions for stage 14.

/// Turns a title into part of an address, with only letters, digits and `-`.
///
/// # Examples
///
/// ```
/// use s14_beyond_the_basics::slug;
///
/// assert_eq!(slug(" Hello, World! "), "hello-world");
/// assert_eq!(slug("?!"), "");
/// ```
pub fn slug(title: &str) -> String {
    // Splitting leaves empty pieces between two symbols in a row, and the
    // filter removes them.
    title
        .to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|piece| !piece.is_empty())
        .collect::<Vec<_>>()
        .join("-")
}

/// Creates a `HashMap` from `key => value` pairs.
// `from` avoids a `mut` variable, and the path starting with `::std` works
// even if whoever calls it has something named `std`.
#[macro_export]
macro_rules! hash_map {
    ($($key:expr => $value:expr),* $(,)?) => {
        ::std::collections::HashMap::from([$(($key, $value)),*])
    };
}

/// The largest of one or more values.
// Each call handles the first value and leaves the rest to the next call.
#[macro_export]
macro_rules! max_of {
    ($only:expr $(,)?) => {
        $only
    };
    ($first:expr, $($rest:expr),+ $(,)?) => {{
        let first = $first;
        let rest = $crate::max_of!($($rest),+);
        if rest > first { rest } else { first }
    }};
}

/// Splits the slice in two at `position`.
///
/// # Panics
///
/// If `position` is greater than the length.
pub fn split_mut<T>(items: &mut [T], position: usize) -> (&mut [T], &mut [T]) {
    let length = items.len();
    assert!(position <= length, "position {position} of {length}");

    let start = items.as_mut_ptr();
    // SAFETY: the `assert!` guarantees that both parts are inside the slice.
    // They don't overlap, and `items` stays borrowed while they exist.
    unsafe {
        (
            std::slice::from_raw_parts_mut(start, position),
            std::slice::from_raw_parts_mut(start.add(position), length - position),
        )
    }
}

/// Measures a text with `strlen`, from C.
pub fn c_length(text: &str) -> Option<usize> {
    unsafe extern "C" {
        fn strlen(text: *const std::ffi::c_char) -> usize;
    }

    // The variable matters: in `CString::new(text).ok()?.as_ptr()`, the text
    // would be freed on that same line and the pointer would point to nothing.
    let text = std::ffi::CString::new(text).ok()?;
    // SAFETY: `text` ends with zero and lives until the end of the function.
    Some(unsafe { strlen(text.as_ptr()) })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn joins_words_with_a_single_hyphen() {
        assert_eq!(slug("a  --  b"), "a-b");
    }

    #[test]
    fn leaves_no_hyphen_at_the_ends() {
        assert_eq!(slug("...a..."), "a");
    }

    #[test]
    fn nothing_useful_becomes_empty() {
        assert_eq!(slug("?!"), "");
    }
}
