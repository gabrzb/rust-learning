use s10_lifetimes::*;

#[test]
fn ex1_longest_line() {
    assert_eq!(longest_line("a\nabc\nab"), "abc");
    assert_eq!(longest_line("one\ntwo"), "one");
    assert_eq!(longest_line(""), "");
}

#[test]
fn ex2_between() {
    let text = String::from("a [b] c");
    let found = {
        let open = String::from("[");
        between(&text, &open, "]")
    };
    assert_eq!(found, Some("b"));

    assert_eq!(between("<<x>>", "<<", ">>"), Some("x"));
    assert_eq!(between("] [a]", "[", "]"), Some("a"));
    assert_eq!(between("[]", "[", "]"), Some(""));
    assert_eq!(between("[a", "[", "]"), None);
    assert_eq!(between("a]", "[", "]"), None);
}

#[test]
fn ex3_entry() {
    let entry = Entry::parse(" port = 80 ");
    assert_eq!((entry.key, entry.value), ("port", "80"));

    let entry = Entry::parse("url=a=b");
    assert_eq!((entry.key, entry.value), ("url", "a=b"));

    let entry = Entry::parse("verbose");
    assert_eq!((entry.key, entry.value), ("verbose", ""));
}

#[test]
fn ex4_name_or() {
    let users = [(1, String::from("Ana")), (2, String::from("Bia"))];
    let name = {
        let id = 2;
        name_or(&users, &id, "nobody")
    };
    assert_eq!(name, "Bia");
    assert_eq!(name_or(&users, &9, "nobody"), "nobody");
}

#[test]
fn ex5_words() {
    let text = String::from("  to be  or not ");
    let first;
    {
        let mut words = Words::new(&text);
        first = words.next_word();
        assert_eq!(words.next_word(), Some("be"));
        assert_eq!(words.next_word(), Some("or"));
        assert_eq!(words.next_word(), Some("not"));
        assert_eq!(words.next_word(), None);
        assert_eq!(words.next_word(), None);
    }
    assert_eq!(first, Some("to"), "the word must outlive `Words`");
}
