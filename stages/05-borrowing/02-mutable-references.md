# Mutable references

A shared reference can't change the value:

```rust
fn shout(text: &String) {
    text.push('!');
}
```

```text
error[E0596]: cannot borrow `*text` as mutable, as it is behind a `&` reference
 --> not_mut.rs:2:5
  |
2 |     text.push('!');
  |     ^^^^ `text` is a `&` reference, so it cannot be borrowed as mutable
```

For that there is `&mut`:

```rust
fn shout(text: &mut String) {
    text.push('!');
}

fn main() {
    let mut word = String::from("hey");
    shout(&mut word);
    println!("{word}"); // hey!
}
```

Permission appears in three places: the variable is `mut`, the call says `&mut`, and so does the parameter. If a call has no `&mut`, you know your variable comes back unchanged.

To replace the whole value, or to work with numbers, use `*`:

```rust
let mut total = 10;
let r = &mut total;
*r += 5;
println!("{total}"); // 15
```

## Readers or one writer

At any moment, a value can have:

- any number of shared references, or
- a single mutable reference.

![Many readers, or a single writer, but never both](diagrams/readers-or-writer.excalidraw.svg)

```rust
fn main() {
    let mut text = String::from("rust");
    let a = &mut text;
    let b = &mut text;
    a.push('!');
    b.push('?');
}
```

```text
error[E0499]: cannot borrow `text` as mutable more than once at a time
 --> two_writers.rs:4:13
  |
3 |     let a = &mut text;
  |             --------- first mutable borrow occurs here
4 |     let b = &mut text;
  |             ^^^^^^^^^ second mutable borrow occurs here
5 |     a.push('!');
  |     - first borrow later used here
```

Two threads writing to the same place at the same time is a **data race**, and this rule makes it impossible. It also helps in code with a single thread, as the next note shows.

A `&mut` is not `Copy`, or there would be two writers.

## Changing items in a loop

```rust
let mut scores = vec![10, 20, 30];

for score in &mut scores {
    *score += 1;
}

println!("{scores:?}"); // [11, 21, 31]
```

```bash
cargo run -p s05-borrowing --example 02_mutable
```

Next: [The borrow checker](03-the-borrow-checker.md)
