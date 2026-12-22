# Async

A server with ten thousand connections spends most of its time waiting for the network. One thread for each would work, but each has its own stack and the system has to switch among all of them. With async, a few threads take care of many waits.

## Futures

An `async` function doesn't run when it is called. It returns a **future**, a value that represents work still to be done. `.await` runs it and waits for the result:

```rust
use std::time::Duration;
use tokio::time::sleep;

async fn fetch(id: u32) -> String {
    sleep(Duration::from_millis(100)).await;
    format!("page {id}")
}

#[tokio::main]
async fn main() {
    let page = fetch(1).await;
    println!("{page}");
}
```

As with iterators, futures are **lazy**. Without `.await`, `fetch(1)` does nothing, and the compiler warns about it.

At each `.await`, if the result isn't ready, the function pauses and gives the thread back. Underneath, the compiler turns the function into an enum with one variant for each pause, which stores the variables needed to go on from there.

## The executor

Someone needs to call the futures and find out when each can continue. That is the **executor**, and the standard library doesn't include one. The most used is [Tokio](https://tokio.rs), and `#[tokio::main]` starts it.

![Tasks that are ready run on a few threads; those that are waiting take up no thread](diagrams/executor.excalidraw.svg)

It must be in `Cargo.toml`, with the parts you will use:

```bash
cargo add tokio --features macros,rt-multi-thread,time
```

## Waiting for several at once

Two `.await`s in a row are still one after the other. To wait at the same time, use `join!`:

```rust
use std::time::{Duration, Instant};
use tokio::time::sleep;

async fn fetch(id: u32) -> String {
    sleep(Duration::from_millis(100)).await;
    format!("page {id}")
}

#[tokio::main]
async fn main() {
    let start = Instant::now();
    fetch(1).await;
    fetch(2).await;
    println!("in a row: about {} ms", start.elapsed().as_millis() / 100 * 100); // 200

    let start = Instant::now();
    let (a, b) = tokio::join!(fetch(1), fetch(2));
    println!("{a}, {b}: about {} ms", start.elapsed().as_millis() / 100 * 100); // 100
}
```

When the number of futures varies, there is `tokio::spawn`, which starts an independent **task** and returns a handle to `.await`. Tasks may move from one thread to another, so what they hold must be `Send + 'static`, just like with `thread::spawn`.

`tokio::time::timeout(limit, future)` gives up after a while and returns `Err`. Giving up on a future is simply dropping it: it stops at the last `.await` it reached.

## Don't block the thread

Between two `.await`s, the thread belongs only to that task. A long calculation, a `std::thread::sleep` or reading a file with `std::fs` stops all the others that depend on it. Use the async versions from Tokio, or send the heavy work to `tokio::task::spawn_blocking`.

Also avoid holding the guard of a `std::sync::Mutex` across an `.await`.

## Threads or async

| Situation | Use |
|---|---|
| calculations that keep the processor busy | threads |
| a few simultaneous waits | threads, which are simpler |
| thousands of connections | async |
| a library you need is async | async |

Async spreads: whoever uses `.await` must be `async` too. Don't start with it if you don't need it.

```bash
cargo run -p s13-concurrency-and-async --example 05_async
```

Now, the [exercises](README.md#exercises).
