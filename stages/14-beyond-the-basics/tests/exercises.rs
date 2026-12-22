// Until the macros are solved, the code after each `todo!()` is unreachable.
#![allow(unreachable_code, clippy::diverging_sub_expression)]

use s14_beyond_the_basics::*;
use std::collections::HashMap;

#[test]
fn ex1_slug() {
    assert_eq!(slug(" Hello, World! "), "hello-world");
    assert_eq!(slug("Rust 1.0 -- released"), "rust-1-0-released");
    assert_eq!(slug("Época"), "época");
    assert_eq!(slug("?!"), "");
    assert_eq!(slug(""), "");
}

#[test]
fn ex2_hash_map() {
    let ages: HashMap<&str, u32> = hash_map! { "Ana" => 30, "Bia" => 10 + 7, };
    assert_eq!(ages, HashMap::from([("Ana", 30), ("Bia", 17)]));

    let empty: HashMap<u8, u8> = hash_map! {};
    assert!(empty.is_empty());
}

#[test]
fn ex3_max_of() {
    let one: i32 = max_of!(7);
    let several: i32 = max_of!(3, 8, 5);
    let first: i32 = max_of!(-1, -2);
    assert_eq!((one, several, first), (7, 8, -1));

    let mut calls = 0;
    let mut next = || {
        calls += 1;
        calls
    };
    let largest: i32 = max_of!(next(), next(), next());
    assert_eq!(largest, 3);
    assert_eq!(calls, 3, "each expression should be evaluated once");
}

#[test]
fn ex4_split_mut() {
    let mut names = ["a", "b", "c"].map(String::from);
    let (left, right) = split_mut(&mut names, 1);
    assert_eq!((left.len(), right.len()), (1, 2));
    std::mem::swap(&mut left[0], &mut right[1]);
    assert_eq!(names, ["c", "b", "a"]);

    assert_eq!(split_mut(&mut names, 0).0.len(), 0);
    assert_eq!(split_mut(&mut names, 3).1.len(), 0);
}

#[test]
fn ex4_split_mut_checks_the_position() {
    let result = std::panic::catch_unwind(|| {
        split_mut(&mut [1, 2, 3], 4);
    });
    let error = result.expect_err("position 4 doesn't fit in 3 items");
    let message = error
        .downcast_ref::<String>()
        .cloned()
        .or(error.downcast_ref::<&str>().map(|m| m.to_string()));
    assert_ne!(message.as_deref(), Some("not yet implemented"));
}

#[test]
fn ex5_c_length() {
    assert_eq!(c_length("rust"), Some(4));
    assert_eq!(c_length("café"), Some(5));
    assert_eq!(c_length(""), Some(0));
    assert_eq!(c_length("a\0b"), None);
}
