use std::error::Error;
use std::num::ParseIntError;

fn add(a: &str, b: &str) -> Result<i32, ParseIntError> {
    println!("adding {a:?} and {b:?}");
    let sum = a.parse::<i32>()? + b.parse::<i32>()?;
    println!("  got to the end"); // skipped when there is an error
    Ok(sum)
}

fn second_word_initial(text: &str) -> Option<char> {
    text.split_whitespace().nth(1)?.chars().next()
}

fn main() -> Result<(), Box<dyn Error>> {
    println!("{:?}", add("2", "3"));
    println!("{:?}", add("2", "x"));

    println!("{:?}", second_word_initial("hello world"));
    println!("{:?}", second_word_initial("hello"));

    // Change "10" to "ten" and see how the program ends.
    let total = add("10", "20")?;
    println!("total: {total}");
    Ok(())
}
