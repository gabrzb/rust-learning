use s06_modeling_data::*;

#[test]
fn ex1_account() {
    let mut account = Account::default();
    assert_eq!(account.balance(), 0);

    account.deposit(100);
    assert_eq!(account.withdraw(30), Some(70));
    assert_eq!(account.withdraw(71), None);
    assert_eq!(
        account.balance(),
        70,
        "a refused withdrawal changed the balance"
    );
    assert_eq!(account.withdraw(70), Some(0));
}

#[test]
fn ex2_shape_area() {
    let circle = Shape::Circle { radius: 2.0 };
    assert!((circle.area() - 12.566).abs() < 0.001);

    let rectangle = Shape::Rectangle {
        width: 2.0,
        height: 3.5,
    };
    assert_eq!(rectangle.area(), 7.0);
    assert_eq!(Shape::Square(3.0).area(), 9.0);
}

#[test]
fn ex3_light_next() {
    assert_eq!(Light::Green.next(), Light::Yellow);
    assert_eq!(Light::Yellow.next(), Light::Red);
    assert_eq!(Light::Red.next(), Light::Green);
}

#[test]
fn ex4_grade() {
    assert_eq!(grade(100), Some('A'));
    assert_eq!(grade(90), Some('A'));
    assert_eq!(grade(89), Some('B'));
    assert_eq!(grade(70), Some('C'));
    assert_eq!(grade(69), Some('F'));
    assert_eq!(grade(0), Some('F'));
    assert_eq!(grade(101), None);
}

#[test]
fn ex5_full_name() {
    assert_eq!(full_name("Ada", None, "Lovelace"), "Ada Lovelace");
    assert_eq!(
        full_name("Alan", Some("Mathison"), "Turing"),
        "Alan Mathison Turing"
    );
}

#[test]
fn ex6_command_parse() {
    assert_eq!(Command::parse("list"), Some(Command::List));
    assert_eq!(
        Command::parse("add buy milk"),
        Some(Command::Add("buy milk".into()))
    );
    assert_eq!(Command::parse("done 3"), Some(Command::Done(3)));

    for invalid in ["", "add", "add ", "done", "done x", "done -1", "fly 3"] {
        assert_eq!(Command::parse(invalid), None, "line: {invalid:?}");
    }
}
