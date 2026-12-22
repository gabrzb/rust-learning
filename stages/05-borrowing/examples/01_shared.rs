fn length(text: &str) -> usize {
    text.len()
}

fn main() {
    let greeting = String::from("hello");
    println!("{greeting} has {} bytes", length(&greeting));

    let a = &greeting;
    let b = a;
    println!("{greeting}, {a}, {b}: all pointing to {:p}", b);

    let names = vec![String::from("Ana"), String::from("Bia")];
    for name in &names {
        println!("{name}");
    }
    println!("still have {} names", names.len());
}
