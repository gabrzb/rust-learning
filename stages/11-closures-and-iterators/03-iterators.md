# Iterators

An iterator is anything that can answer "what is the next item?":

```rust
trait Iterator {
    type Item;
    fn next(&mut self) -> Option<Self::Item>;
}
```

`Some` brings an item, and `None` says it is over. The `for` does just that underneath: it calls `next` until it gets a `None`.

```rust
let numbers = [10, 20];
let mut iter = numbers.iter();
println!("{:?} {:?} {:?}", iter.next(), iter.next(), iter.next());
// Some(10) Some(20) None
```

`iter` is `mut` because each call advances its position.

## Three ways to start

They match the three `for` loops of stage 7:

| Method | Gives | The collection |
|---|---|---|
| `iter()` | `&T` | is only read |
| `iter_mut()` | `&mut T` | can have items changed |
| `into_iter()` | `T` | is consumed |

`for x in &list` calls `iter()`, and `for x in list` calls `into_iter()`.

## Nothing happens until someone asks

Methods such as `map` and `filter` don't go through the list. They return another iterator that knows what to do **when asked for an item**. This is called being **lazy**:

```rust
let result: Vec<i32> = [1, 2, 3, 4]
    .iter()
    .map(|n| { print!("map({n}) "); n * n })
    .filter(|n| { print!("filter({n}) "); n % 2 == 0 })
    .collect();
println!("{result:?}");
```

```text
map(1) filter(1) map(2) filter(4) map(3) filter(9) map(4) filter(16) [4, 16]
```

The order shows that each item crosses the whole chain before the next one starts. No list is created between the steps:

![Each item crosses the whole chain before the next one enters](diagrams/iterator-chain.excalidraw.svg)

It also means you can work with an endless sequence, as long as someone stops asking:

```rust
let squares: Vec<u32> = (1..).map(|n| n * n).take_while(|n| *n < 50).collect();
println!("{squares:?}"); // [1, 4, 9, 16, 25, 36, 49]
```

If you forget the consumer at the end, nothing runs and the compiler warns: `iterators are lazy and do nothing unless consumed`.

## Writing your own

By implementing `next`, you get all the other methods, since they have a default implementation:

```rust
struct Countdown(u32);

impl Iterator for Countdown {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        if self.0 == 0 {
            return None;
        }
        self.0 -= 1;
        Some(self.0 + 1)
    }
}

let text: Vec<String> = Countdown(3).map(|n| n.to_string()).collect();
println!("{}", text.join(", ")); // 3, 2, 1
```

The `Words` you wrote in stage 10 is one `impl Iterator` away from working in a `for`.

## And the speed?

After optimization, a chain usually becomes the same machine code as the equivalent `for`, and may even skip index checks. Choose the form that reads better.

```bash
cargo run -p s11-closures-and-iterators --example 03_iterators
```

Next: [Adapters and consumers](04-adapters-and-consumers.md)
