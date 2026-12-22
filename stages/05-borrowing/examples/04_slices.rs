fn sum(numbers: &[i32]) -> i32 {
    let mut total = 0;
    for n in numbers {
        total += n;
    }
    total
}

fn main() {
    let text = String::from("hello world");
    let world = &text[6..];
    println!("text starts at  {:p}", text.as_ptr());
    println!("world starts at {:p}, len {}", world.as_ptr(), world.len());

    let list = vec![1, 2, 3, 4];
    let array = [10, 20];
    println!("Vec: {}", sum(&list));
    println!("part of the Vec: {}", sum(&list[1..3]));
    println!("array: {}", sum(&array));

    println!("{:?} / {:?}", "café".get(..3), "café".get(..4));
}
