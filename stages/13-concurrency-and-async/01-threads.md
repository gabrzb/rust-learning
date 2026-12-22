# Threads

`thread::spawn` runs a closure in another thread and returns a handle:

```rust
use std::thread;

let handle = thread::spawn(|| {
    (1..=10).sum::<u32>()
});

println!("main keeps working");
let total = handle.join().unwrap();
println!("{total}"); // 55
```

`join` waits for the end and delivers what the closure returned. The `Result` exists because the thread may have panicked: a panic brings down only the thread where it happened, and `join` returns `Err`.

When `main` ends, the program ends, even if other threads are still running. If the work matters, call `join`.

## Using data from outside

```rust
use std::thread;

fn main() {
    let names = vec!["Ana", "Bia"];
    let handle = thread::spawn(|| println!("{names:?}"));
    handle.join().unwrap();
}
```

```text
error[E0373]: closure may outlive the current function, but it borrows `names`, which is owned by the current function
 --> thread_borrow.rs:5:32
  |
5 |     let handle = thread::spawn(|| println!("{names:?}"));
  |                                ^^            ----- `names` is borrowed here
  |                                |
  |                                may outlive borrowed value `names`
```

The new thread could go on after the end of the function that owns `names`. For `spawn`, the closure needs to be `'static`: it can't borrow anything that might expire. With `move`, it becomes the owner:

```rust
use std::thread;

let names = vec!["Ana", "Bia"];
let handle = thread::spawn(move || names.len());
println!("{}", handle.join().unwrap()); // 2
```

## Borrowing with scope

If the threads end before the function does, borrowing would be safe. `thread::scope` guarantees that, because it only returns when all of its threads have finished:

```rust
use std::thread;

let numbers = vec![1, 2, 3, 4, 5, 6];
let (left, right) = numbers.split_at(3);

let total: i32 = thread::scope(|s| {
    let a = s.spawn(|| left.iter().sum::<i32>());
    let b = s.spawn(|| right.iter().sum::<i32>());
    a.join().unwrap() + b.join().unwrap()
});
println!("{total} of {} numbers", numbers.len()); // 21 of 6 numbers
```

Nothing was copied or moved. For splitting a calculation, this is usually the simplest way.

## How many

Creating a thread costs far more than calling a function, and having more of them than processor cores doesn't speed up a calculation. `thread::available_parallelism()` tells how many can run at once. To do heavy work on collections, look at the `rayon` crate, which splits it for you: `iter()` becomes `par_iter()`.

```bash
cargo run -p s13-concurrency-and-async --example 01_threads
```

Next: [Channels](02-channels.md)
