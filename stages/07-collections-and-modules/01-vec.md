# Vec

`Vec<T>` is a list that grows, with items of a single type stored side by side on the heap.

```rust
let mut queue: Vec<u32> = Vec::new();
queue.push(10);
queue.push(20);

let primes = vec![2, 3, 5, 7];
println!("{} {}", queue.len(), primes.len());
```

It keeps a pointer, a length and a capacity, and it grows like the `String` of stage 3. In fact, a `String` is a `Vec<u8>` that guarantees valid text.

![When the capacity runs out, the Vec moves its items to a larger area](diagrams/vec-growth.excalidraw.svg)

If there happens to be free space right after the area, the allocator can extend it and move nothing. You can't count on that, which is why the borrow checker always assumes the items may move.

This layout has consequences for the cost of each operation:

| Operation | Cost |
|---|---|
| read or change by index | constant |
| `push` and `pop` at the end | constant on average |
| `insert(0, x)` and `remove(0)` | shifts all the other items |
| `swap_remove(i)` | constant, but changes the order |

To take items from both ends, use `VecDeque`, also in `std::collections`.

## Reading

```rust
let primes = vec![2, 3, 5, 7];
println!("{}", primes[1]);        // 3
println!("{:?}", primes.get(1));  // Some(3)
println!("{:?}", primes.get(99)); // None
```

With `[]`, an invalid index is a bug in your code, and the program panics. With `get`, it is an expected situation that you handle. Choose according to which of the two applies.

## Three ways to go through it

```rust
let mut words = vec![String::from("a"), String::from("b")];

for word in &words { print!("{word} "); }        // &String: reads
for word in &mut words { word.push('!'); }       // &mut String: changes
for word in words { print!("{word} "); }         // String: takes everything
```

After the last one, `words` no longer exists. If you need the position, `words.iter().enumerate()` gives pairs `(index, &item)`.

## Changing the size while going through it

The borrow checker forbids adding or removing items inside a `for` over the same `Vec`. To filter items, there is `retain`:

```rust
let mut numbers = vec![1, 2, 3, 4, 5, 6];
numbers.retain(|n| n % 2 == 0);
println!("{numbers:?}"); // [2, 4, 6]
```

Other methods worth knowing: `sort`, `dedup`, `contains`, `extend`, `truncate` and `join`, for lists of text.

```bash
cargo run -p s07-collections-and-modules --example 01_vec
```

Next: [Text and UTF-8](02-text-and-utf8.md)
