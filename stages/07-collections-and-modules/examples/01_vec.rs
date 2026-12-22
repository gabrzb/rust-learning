fn main() {
    let mut queue: Vec<u32> = Vec::new();
    let mut last = queue.capacity();
    for n in 1..=9 {
        queue.push(n);
        if queue.capacity() != last {
            last = queue.capacity();
            println!("len {} -> capacity {last}", queue.len());
        }
    }

    println!("{:?} {:?}", queue.get(1), queue.get(99));

    queue.retain(|n| n % 2 == 0);
    println!("even ones: {queue:?}");

    let mut words = vec![String::from("b"), String::from("a")];
    for word in &mut words {
        word.push('!');
    }
    words.sort();
    for (i, word) in words.iter().enumerate() {
        println!("{i}: {word}");
    }
    println!("{}", words.join(" "));
}
