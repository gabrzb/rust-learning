pub fn hint(guess: u32, secret: u32) -> &'static str {
    if guess < secret {
        "Too low!"
    } else if guess > secret {
        "Too high!"
    } else {
        ""
    }
}

pub fn victory_message(tries: u32) -> String {
    let unit = if tries == 1 { "try" } else { "tries" };
    format!("You got it in {tries} {unit}!")
}
