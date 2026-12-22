use guessing_game::{hint, victory_message};

#[test]
fn hints() {
    assert_eq!(hint(10, 50), "Too low!");
    assert_eq!(hint(90, 50), "Too high!");
    assert_eq!(hint(50, 50), "");
}

#[test]
fn victory() {
    assert_eq!(victory_message(1), "You got it in 1 try!");
    assert_eq!(victory_message(3), "You got it in 3 tries!");
}
