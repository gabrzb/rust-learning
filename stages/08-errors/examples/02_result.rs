use std::fs;

fn withdraw(balance: u32, amount: u32) -> Result<u32, String> {
    if amount > balance {
        return Err(format!("{} short", amount - balance));
    }
    Ok(balance - amount)
}

fn main() {
    println!("{:?}", withdraw(100, 30));
    println!("{:?}", withdraw(100, 130));

    match fs::read_to_string("this-file-does-not-exist.txt") {
        Ok(text) => println!("{} bytes", text.len()),
        Err(error) => println!("couldn't read it: {error} ({:?})", error.kind()),
    }

    for text in ["42", "4x2", "", "99999999999"] {
        match text.parse::<i32>() {
            Ok(n) => println!("{text:?} is {n}"),
            Err(e) => println!("{text:?}: {e}"),
        }
    }
}
