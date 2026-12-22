use s01_setup::*;

#[test]
fn ex1_add() {
    assert_eq!(add(2, 3), 5);
    assert_eq!(add(-4, 4), 0);
}

#[test]
fn ex2_greet() {
    assert_eq!(greet("Ana"), "Hello, Ana!");
}
