use s03_memory::*;

#[test]
fn ex1_spare_bytes() {
    let mut text = String::with_capacity(50);
    text.push_str("rust");
    let expected = text.capacity() - 4;

    assert_eq!(spare_bytes(text), expected);
    assert_eq!(spare_bytes(String::new()), 0);
}

#[test]
fn ex2_line_of_x() {
    assert_eq!(line_of_x(3), "xxx");
    assert_eq!(line_of_x(0), "");

    // Growing little by little, the capacity would end up at 128.
    let line = line_of_x(100);
    assert_eq!(line.len(), 100);
    assert_eq!(line.capacity(), 100, "the memory was not reserved at once");
}

#[test]
fn ex3_trim_capacity() {
    let mut text = String::with_capacity(1000);
    text.push_str("rust");

    let trimmed = trim_capacity(text);

    assert_eq!(trimmed, "rust");
    assert_eq!(trimmed.capacity(), 4);
}

// These numbers follow the current growth of `String`: 8, 16, 32, 64, 128...
#[test]
fn ex4_count_growths() {
    assert_eq!(count_growths(0), 0);
    assert_eq!(count_growths(1), 1);
    assert_eq!(count_growths(8), 1);
    assert_eq!(count_growths(9), 2);
    assert_eq!(count_growths(100), 5);
}
