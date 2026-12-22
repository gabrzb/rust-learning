use s09_generics_and_traits::*;

#[test]
fn ex1_smallest() {
    assert_eq!(smallest(&[3, 1, 2]), Some(&1));
    assert_eq!(smallest(&[0.5, -1.5]), Some(&-1.5));
    assert_eq!(smallest(&["b", "a"]), Some(&"a"));
    assert_eq!(smallest::<i32>(&[]), None);

    let tied = [String::from("a"), String::from("a")];
    assert!(std::ptr::eq(smallest(&tied).unwrap(), &tied[0]));
}

#[test]
fn ex2_join() {
    assert_eq!(join(&[1, 2, 3], ", "), "1, 2, 3");
    assert_eq!(join(&["a"], "-"), "a");
    assert_eq!(join::<char>(&[], "-"), "");
}

#[test]
fn ex3_stack() {
    let mut stack = Stack::new();
    assert_eq!(stack.pop(), None);

    stack.push(String::from("a"));
    stack.push(String::from("b"));
    assert_eq!(stack.peek().map(String::as_str), Some("b"));
    assert_eq!(stack.pop().as_deref(), Some("b"));
    assert_eq!(stack.pop().as_deref(), Some("a"));
    assert_eq!(stack.peek(), None);
}

#[test]
fn ex4_character() {
    let ana = Human { name: "Ana".into() };
    assert_eq!(ana.introduce(), "I am Ana");

    let robot = Robot { id: 7 };
    assert_eq!(robot.name(), "robot-7");
    assert_eq!(robot.introduce(), "UNIT 7 ONLINE");
}

#[test]
fn ex5_money() {
    let total = Money { cents: 1000 } + Money { cents: 205 };
    assert_eq!(total, Money { cents: 1205 });
    assert_eq!(total.to_string(), "$12.05");
    assert_eq!(Money { cents: 7 }.to_string(), "$0.07");
}

#[test]
fn ex6_roll_call() {
    let characters: Vec<Box<dyn Character>> = vec![
        Box::new(Robot { id: 1 }),
        Box::new(Human { name: "Bia".into() }),
    ];
    assert_eq!(roll_call(&characters), ["UNIT 1 ONLINE", "I am Bia"]);
    assert!(roll_call(&[]).is_empty());
}
