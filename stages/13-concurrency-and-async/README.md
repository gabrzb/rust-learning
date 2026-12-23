# 13. Concurrency and async

Most bugs in programs with several threads come from two of them touching the same data at the same time. In Rust, code with that problem doesn't compile. The rules are the ones you already know, ownership and borrowing, now applied across threads.

The stage has two halves. **Threads** serve to split up work that uses the processor. **Async** serves to wait for many things at once, such as network connections, without one thread for each.

## Notes

1. [Threads](01-threads.md): running in parallel
2. [Channels](02-channels.md): passing values from one to another
3. [Shared state](03-shared-state.md): `Mutex` and `Arc`
4. [Send and Sync](04-send-and-sync.md): how the compiler knows
5. [Async](05-async.md): waiting without holding a thread

## Predict first

Decide whether each snippet compiles and what it prints. The answers are in the [solutions](../../solutions/13-concurrency-and-async/README.md).

**A**

```rust
use std::thread;

let mut n = 1;
let handle = thread::spawn(move || {
    n += 1;
    n
});
println!("{} {n}", handle.join().unwrap());
```

**B**

```rust
use std::sync::mpsc;

let (sender, receiver) = mpsc::channel();
let other = sender.clone();
sender.send(1).unwrap();
other.send(2).unwrap();
drop(sender);
drop(other);
println!("{}", receiver.iter().sum::<i32>());
```

**C**

```rust
use std::sync::Mutex;

let total = Mutex::new(0);
std::thread::scope(|s| {
    for _ in 0..4 {
        s.spawn(|| *total.lock().unwrap() += 10);
    }
});
println!("{}", total.into_inner().unwrap());
```

## Exercises

There are five exercises in [src/lib.rs](src/lib.rs): three with threads and two with async.

```bash
cargo test -p s13-concurrency-and-async
```

## Further reading

- [The Book: Fearless Concurrency](https://doc.rust-lang.org/book/ch16-00-concurrency.html)
- [The Book: Async and Await](https://doc.rust-lang.org/book/ch17-00-async-await.html)
- [std::sync](https://doc.rust-lang.org/std/sync/index.html)
