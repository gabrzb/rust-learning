# Shared state

When all the threads need to see and change the same value, use a `Mutex`. It holds the data inside and only gives access to one thread at a time:

```rust
use std::sync::Mutex;

let balance = Mutex::new(100);
{
    let mut guard = balance.lock().unwrap();
    *guard += 50;
} // the guard is dropped here, and the lock is released
println!("{}", *balance.lock().unwrap()); // 150
```

`lock` waits for its turn and returns a **guard**, which works as a `&mut`. In other languages, the lock and the data are separate things, and nothing stops you from touching the data without locking. Here the data is inside, and there is no other way to it. You can't forget to unlock either, because the drop does it.

![Three threads want the data; one holds the guard and the others wait](diagrams/mutex.excalidraw.svg)

## Sharing with Arc

The `Mutex` needs to belong to several threads. `Rc` doesn't work here, since its counter isn't protected. `Arc` is its version for threads, with an *atomic* counter:

```rust
use std::sync::{Arc, Mutex};
use std::thread;

let total = Arc::new(Mutex::new(0));
let mut handles = Vec::new();

for i in 1..=4 {
    let total = Arc::clone(&total);
    handles.push(thread::spawn(move || {
        *total.lock().unwrap() += i;
    }));
}

for handle in handles {
    handle.join().unwrap();
}
println!("{}", total.lock().unwrap()); // 10
```

The pair is the same as `Rc<RefCell<T>>`: several owners on the outside, permission to change on the inside. With `thread::scope`, a plain `&Mutex` is enough and the `Arc` isn't needed.

## Precautions

**Hold the lock for a short time.** While the guard exists, the others wait. Do the heavy calculation first, and lock only to store the result.

**Deadlock still exists.** If a thread holds A and waits for B while another holds B and waits for A, neither moves on. The compiler doesn't detect this. Always locking in the same order avoids it. Calling `lock` twice in the same thread, with the first guard still alive, also gets stuck or panics.

**The guard may live longer than it seems.** In `match total.lock().unwrap().get(0) { ... }`, the lock lasts for the whole `match`. Take the value out into a variable first.

**What the `unwrap` is for.** If a thread panics while holding the lock, the data may be half changed, and the `Mutex` becomes *poisoned*: the next `lock` returns `Err`. With `unwrap`, the panic spreads, which is usually what you want.

## Alternatives

- `RwLock` allows several readers at once, or one writer. It pays off when there are many reads and they take long.
- `AtomicU64`, `AtomicBool` and the like change a single number without a lock: `counter.fetch_add(1, Ordering::Relaxed)`.
- `OnceLock` and `LazyLock` store a value that is calculated only once, on first use.

Between a channel and a `Mutex`: if the data **passes** from one to another, use a channel. If everyone looks at the same thing, use a `Mutex`.

```bash
cargo run -p s13-concurrency-and-async --example 03_shared_state
```

Next: [Send and Sync](04-send-and-sync.md)
