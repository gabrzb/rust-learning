fn first_char_upper(text: &str) -> String {
    let Some(first) = text.chars().next() else {
        return String::new();
    };

    first.to_uppercase().to_string()
}

fn main() {
    let numbers = [10, 20, 30];

    for position in [1, 5] {
        match numbers.get(position) {
            Some(n) => println!("position {position}: {n}"),
            None => println!("position {position}: nothing"),
        }
    }

    println!("{:?} {:?}", first_char_upper("rust"), first_char_upper(""));

    let first = numbers.first();
    println!("{:?}", first.map(|n| n * 10));
    println!("{}", numbers.get(9).unwrap_or(&0));

    let mut slot = Some(String::from("key"));
    let taken = slot.take();
    println!("taken: {taken:?}, slot: {slot:?}");
}
