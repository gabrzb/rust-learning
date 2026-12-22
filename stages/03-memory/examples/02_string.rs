fn main() {
    let mut text = String::new();
    let mut last = text.capacity();
    println!("empty: capacity {last}");

    for _ in 0..40 {
        text.push('x');
        if text.capacity() != last {
            last = text.capacity();
            println!("len {:2} -> capacity {last}", text.len());
        }
    }

    let reserved = String::with_capacity(40);
    println!(
        "reserved: len {}, capacity {}",
        reserved.len(),
        reserved.capacity()
    );

    let literal = "rust";
    let copy = String::from(literal);
    println!("literal at {:p}, inside the program", literal.as_ptr());
    println!("copy at    {:p}, on the heap", copy.as_ptr());
}
