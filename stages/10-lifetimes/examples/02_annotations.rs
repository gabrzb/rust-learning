fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    if b.len() > a.len() { b } else { a }
}

fn after<'a>(text: &'a str, marker: &str) -> &'a str {
    match text.find(marker) {
        Some(i) => &text[i + marker.len()..],
        None => "",
    }
}

fn main() {
    let first = String::from("a long text");
    {
        let second = String::from("short");
        // Fine: the result is used while both exist.
        println!("{}", longest(&first, &second));
    }

    let line = String::from("name: Ana");
    let value;
    {
        let marker = String::from(": ");
        value = after(&line, &marker);
    }
    println!("{value}");
}
