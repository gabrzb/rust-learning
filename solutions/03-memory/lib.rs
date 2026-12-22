//! Solutions for stage 3.

pub fn spare_bytes(text: String) -> usize {
    text.capacity() - text.len()
}

// `x` takes one byte in UTF-8, so the number of letters is the number of bytes.
pub fn line_of_x(times: usize) -> String {
    let mut line = String::with_capacity(times);
    for _ in 0..times {
        line.push('x');
    }
    line
}

// The text may be moved to a smaller area, so this isn't free either.
// It pays off when the value will live for a long time.
pub fn trim_capacity(text: String) -> String {
    let mut text = text;
    text.shrink_to_fit();
    text
}

pub fn count_growths(n: usize) -> u32 {
    let mut text = String::new();
    let mut growths = 0;
    for _ in 0..n {
        let before = text.capacity();
        text.push('x');
        if text.capacity() != before {
            growths += 1;
        }
    }
    growths
}
