# Channels

A channel carries values from one thread to another. One side sends, the other receives, in the order they were sent:

```rust
use std::sync::mpsc;
use std::thread;

let (sender, receiver) = mpsc::channel();

thread::spawn(move || {
    for i in 1..=3 {
        sender.send(i * 10).unwrap();
    }
});

for value in receiver {
    print!("{value} "); // 10 20 30
}
```

![Several senders put values in a queue, and a single receiver takes them out](diagrams/channel.excalidraw.svg)

`send` receives the value **by move**. After sending, that thread can no longer touch it, so there is no way for two threads to change the same data. For a `String` or a `Vec`, what travels is the pointer, not the content.

## When it ends

The `for` over the receiver waits for each value and ends when **all the senders have been dropped**. In the example, the sender was moved into the thread and leaves along with it.

`mpsc` stands for *multiple producer, single consumer*. To have several senders, clone the first one:

```rust
use std::sync::mpsc;
use std::thread;

let (sender, receiver) = mpsc::channel();

for id in 0..3 {
    let sender = sender.clone();
    thread::spawn(move || sender.send(id).unwrap());
}
drop(sender); // without this line, the program never ends

let mut ids: Vec<i32> = receiver.iter().collect();
ids.sort();
println!("{ids:?}"); // [0, 1, 2]
```

The original sender stays in `main`. If it isn't dropped, the receiver keeps waiting for something that will never arrive. It is the most common mistake with channels.

The order between different threads isn't defined, which is the reason for the `sort`.

## Other ways to receive

| Method | If there is nothing |
|---|---|
| `recv()` | waits, and returns `Err` when there are no more senders |
| `try_recv()` | returns `Err` right away |
| `recv_timeout(d)` | waits at most `d` |

## With a limit

If one side produces faster than the other consumes, the queue grows until it takes up all the memory. `mpsc::sync_channel(100)` accepts up to 100 values waiting, and then `send` blocks until there is room.

```bash
cargo run -p s13-concurrency-and-async --example 02_channels
```

Next: [Shared state](03-shared-state.md)
