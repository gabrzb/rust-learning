fn shout(text: &mut String) {
    text.push('!');
}

fn main() {
    let mut word = String::from("hey");
    shout(&mut word);
    shout(&mut word);
    println!("{word}");

    let mut total = 10;
    let r = &mut total;
    *r += 5;
    println!("{total}");

    let mut scores = vec![10, 20, 30];
    for score in &mut scores {
        *score += 1;
    }
    println!("{scores:?}");
}
