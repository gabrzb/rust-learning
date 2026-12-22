use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let total = Arc::new(Mutex::new(0));
    let mut handles = Vec::new();
    for i in 1..=4 {
        let total = Arc::clone(&total);
        handles.push(thread::spawn(move || {
            let result = i * i; // outside the lock
            *total.lock().unwrap() += result;
        }));
    }
    for handle in handles {
        handle.join().unwrap();
    }
    println!("total: {}", total.lock().unwrap());

    // With `scope`, there is no need for `Arc`.
    let names = Mutex::new(Vec::new());
    let count = AtomicU32::new(0);
    thread::scope(|s| {
        for name in ["Ana", "Bia", "Caio"] {
            let (names, count) = (&names, &count);
            s.spawn(move || {
                names.lock().unwrap().push(name);
                count.fetch_add(1, Ordering::Relaxed);
            });
        }
    });
    let mut names = names.into_inner().unwrap();
    names.sort();
    println!("{names:?}, count: {}", count.into_inner());
}
