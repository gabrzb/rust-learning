enum List {
    Item(i32, Box<List>),
    End,
}

fn sum(list: &List) -> i32 {
    match list {
        List::Item(n, rest) => n + sum(rest),
        List::End => 0,
    }
}

fn shout(text: &str) -> String {
    text.to_uppercase()
}

fn main() {
    let list = List::Item(1, Box::new(List::Item(2, Box::new(List::End))));
    println!("sum: {}", sum(&list));
    println!("a List takes {} bytes", size_of::<List>());

    let name = Box::new(String::from("ana"));
    println!("{}", shout(&name));

    let large = Box::new([0_u8; 1000]);
    println!(
        "on the stack: {} bytes, on the heap: {}",
        size_of_val(&large),
        size_of_val(&*large)
    );
}
