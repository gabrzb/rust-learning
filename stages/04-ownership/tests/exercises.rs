use s04_ownership::support::{Log, Resource};
use s04_ownership::*;

#[test]
fn ex1_duplicate() {
    let text = String::from("rust");
    let original = text.as_ptr();

    let (a, b) = duplicate(text);

    assert_eq!((a.as_str(), b.as_str()), ("rust", "rust"));
    assert!(
        a.as_ptr() == original || b.as_ptr() == original,
        "one of the two should be `text` itself, not a clone"
    );
}

#[test]
fn ex2_longest() {
    assert_eq!(longest("go".into(), "rust".into()), "rust");
    assert_eq!(longest("rust".into(), "go".into()), "rust");

    let a = String::from("abc");
    let original = a.as_ptr();
    let winner = longest(a, "xyz".into());
    assert_eq!(winner, "abc", "on a tie, the first one wins");
    assert_eq!(winner.as_ptr(), original, "the text was copied");
}

#[test]
fn ex3_swap() {
    let pair = (String::from("a"), String::from("b"));
    let (ptr_a, ptr_b) = (pair.0.as_ptr(), pair.1.as_ptr());

    let (x, y) = swap(pair);

    assert_eq!((x.as_str(), y.as_str()), ("b", "a"));
    assert_eq!(
        (x.as_ptr(), y.as_ptr()),
        (ptr_b, ptr_a),
        "the text was copied"
    );
}

#[test]
fn ex4_complete() {
    let mut base = String::with_capacity(32);
    base.push_str("rail");
    let original = base.as_ptr();

    let result = complete(base, "way".into());

    assert_eq!(result, "railway");
    assert_eq!(
        result.as_ptr(),
        original,
        "the memory of `base` was not reused"
    );
}

#[test]
fn ex5_drop_in_order() {
    let log = Log::default();
    let new = |name| Resource::new(name, &log);

    drop_in_order(new("first"), new("second"), new("third"));

    assert_eq!(*log.borrow(), ["first", "second", "third"]);
}
