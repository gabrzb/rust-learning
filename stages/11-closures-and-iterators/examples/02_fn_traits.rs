fn repeat(times: u32, mut action: impl FnMut(u32)) {
    for i in 0..times {
        action(i);
    }
}

fn once(action: impl FnOnce() -> String) -> String {
    action()
}

fn main() {
    let mut sum = 0;
    repeat(4, |i| sum += i);
    println!("sum: {sum}");

    let name = String::from("Ana");
    println!("{}", once(|| name)); // gives `name` away

    let steps: Vec<Box<dyn Fn(i32) -> i32>> = vec![Box::new(|n| n + 1), Box::new(|n| n * 10)];
    let mut value = 1;
    for step in &steps {
        value = step(value);
    }
    println!("value: {value}");
}
