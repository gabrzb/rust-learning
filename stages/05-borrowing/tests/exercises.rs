use s05_borrowing::*;

#[test]
fn ex1_count_vowels() {
    assert_eq!(count_vowels("ownership"), 3);
    assert_eq!(count_vowels("rhythm"), 0);
    assert_eq!(count_vowels(""), 0);
}

#[test]
fn ex2_add_bonus() {
    let mut scores = vec![10, 20, 30];
    add_bonus(&mut scores, 5);
    assert_eq!(scores, [15, 25, 35]);

    add_bonus(&mut scores[..1], 100);
    assert_eq!(scores, [115, 25, 35]);
}

#[test]
fn ex3_pour() {
    let mut from = String::from("world");
    let mut to = String::from("hello ");
    let reserved = from.capacity();

    pour(&mut from, &mut to);

    assert_eq!(to, "hello world");
    assert_eq!(from, "");
    assert_eq!(from.capacity(), reserved, "`from` lost its memory");
}

#[test]
fn ex4_first_word() {
    assert_eq!(first_word("hello big world"), "hello");
    assert_eq!(first_word("hello"), "hello");
    assert_eq!(first_word(" hello"), "");
    assert_eq!(first_word(""), "");
}

#[test]
fn ex5_without_ends() {
    assert_eq!(without_ends(&[1, 2, 3, 4]), [2, 3]);
    assert_eq!(without_ends(&[1, 2]), []);
    assert_eq!(without_ends(&[1]), []);
    assert_eq!(without_ends(&[]), []);
}

#[test]
fn ex6_longest_name() {
    let names = ["Bia", "Joana", "Pedro"].map(String::from);
    let longest = longest_name(&names);
    assert_eq!(longest, "Joana");
    assert!(std::ptr::eq(longest, &names[1]), "the name was copied");
}
