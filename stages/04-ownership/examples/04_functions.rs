fn length(text: String) -> usize {
    text.len()
} // `text` is dropped here

fn with_exclamation(mut text: String) -> String {
    text.push('!');
    text
}

fn double(n: i32) -> i32 {
    n * 2
}

fn main() {
    let n = 21;
    println!("twice {n} is {}", double(n));

    let greeting = String::from("hello");
    let greeting = with_exclamation(greeting);
    println!("{greeting}");

    println!("{} bytes", length(greeting));
    // From here on, `greeting` no longer exists.
}
