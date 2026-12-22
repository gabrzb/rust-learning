use std::thread;

fn main() {
    let handle = thread::spawn(|| (1..=10).sum::<u32>());
    println!("sum: {}", handle.join().unwrap());

    let numbers = [1, 2, 3, 4, 5, 6];
    let (left, right) = numbers.split_at(3);
    let total: i32 = thread::scope(|s| {
        let a = s.spawn(|| left.iter().sum::<i32>());
        let b = s.spawn(|| right.iter().sum::<i32>());
        a.join().unwrap() + b.join().unwrap()
    });
    println!("total: {total} of {} numbers", numbers.len());

    if let Ok(cores) = thread::available_parallelism() {
        println!("threads that can run at once here: {cores}");
    }

    // The panic message shows up, but the program goes on.
    let failed = thread::spawn(|| panic!("only this thread falls")).join();
    println!("did it fail? {}", failed.is_err());
}
