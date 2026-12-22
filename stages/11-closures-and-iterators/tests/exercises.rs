use s11_closures_and_iterators::*;

#[test]
fn ex1_apply() {
    assert_eq!(apply(3, 1, |n| n * 2), 8);
    assert_eq!(apply(0, 7, |n| n * 2), 7);

    let step = 10;
    assert_eq!(apply(2, 0, |n| n + step), 20);
}

#[test]
fn ex2_counter() {
    let mut a = counter(5);
    let mut b = counter(0);
    assert_eq!((a(), a(), a()), (5, 6, 7));
    assert_eq!(b(), 0, "each counter is independent");
}

#[test]
fn ex3_sum_even_squares() {
    assert_eq!(sum_even_squares(&[1, 2, 3, 4]), 20);
    assert_eq!(sum_even_squares(&[-2, 5]), 4);
    assert_eq!(sum_even_squares(&[]), 0);
}

#[test]
fn ex4_names_from_age() {
    let people = [("Ana", 30), ("Bia", 17), ("Caio", 18)].map(|(name, age)| Person {
        name: name.to_string(),
        age,
    });
    assert_eq!(names_from_age(&people, 18), ["Ana", "Caio"]);
    assert!(names_from_age(&people, 99).is_empty());
}

#[test]
fn ex5_parse_all() {
    assert_eq!(parse_all(&["1", "-2", "3"]), Ok(vec![1, -2, 3]));
    assert_eq!(parse_all(&[]), Ok(vec![]));
    assert_eq!(
        parse_all(&["1", "", "x"]),
        Err("".parse::<i32>().unwrap_err())
    );
}

#[test]
fn ex6_positions() {
    assert_eq!(positions(&['a', 'b', 'a'], &'a'), [0, 2]);
    assert!(positions(&[1, 2], &3).is_empty());
}

#[test]
fn ex7_fibonacci() {
    let first: Vec<u64> = Fibonacci::new().take(8).collect();
    assert_eq!(first, [0, 1, 1, 2, 3, 5, 8, 13]);

    assert_eq!(Fibonacci::new().last(), Some(12_200_160_415_121_876_738));
    assert_eq!(Fibonacci::new().count(), 94);
}
