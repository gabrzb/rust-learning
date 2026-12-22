use std::io::{self, Write};

use guessing_game::{hint, victory_message};

fn main() {
    let secret = rand::random_range(1..=100);
    let mut tries = 0;

    println!("I'm thinking of a number from 1 to 100.");

    loop {
        print!("Your guess: ");
        io::stdout().flush().unwrap();

        // A new `String` on each round, because `read_line` adds to the end.
        let mut line = String::new();
        if io::stdin().read_line(&mut line).unwrap() == 0 {
            println!("\nSee you next time!");
            return;
        }

        let Ok(guess) = line.trim().parse::<u32>() else {
            println!("Please type a whole number.");
            continue;
        };

        tries += 1;

        if guess == secret {
            println!("{}", victory_message(tries));
            return;
        }
        println!("{}", hint(guess, secret));
    }
}
