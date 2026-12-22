# The borrow checker

Three errors account for most of the fights with the compiler at first. Each one protects you from a real bug.

## Changing while someone reads

```rust
fn main() {
    let mut scores = vec![10, 20, 30];
    let first = &scores[0];
    scores.push(40);
    println!("{first}");
}
```

```text
error[E0502]: cannot borrow `scores` as mutable because it is also borrowed as immutable
 --> push_while_borrowed.rs:4:5
  |
3 |     let first = &scores[0];
  |                  ------ immutable borrow occurs here
4 |     scores.push(40);
  |     ^^^^^^^^^^^^^^^ mutable borrow occurs here
5 |     println!("{first}");
  |                ----- immutable borrow later used here
```

It may seem excessive, since `push` doesn't touch the first item. But remember [how a `String` grows](../03-memory/02-inside-a-string.md#growing): when the capacity runs out, the content moves to another area. A `Vec` works the same way, and `first` would be left pointing to freed memory. In C++ this code compiles and sometimes works.

There are two ways out. If the item is `Copy`, keep the value instead of the reference: `let first = scores[0];`. Otherwise, finish using the reference before changing the `Vec`.

## A borrow ends at its last use

The second way out works because a reference doesn't last until the closing brace. It lasts until the last time it is used:

```rust
let mut scores = vec![10, 20, 30];
let first = &scores[0];
println!("{first}"); // last use of `first`
scores.push(40);     // no one is borrowing anymore
println!("{}", scores.len()); // 4
```

When you get stuck on an E0502 or an E0499, look for the `later used here` in the message. Often it is enough to change the order of two lines.

## Pointing to something that is gone

```rust
fn main() {
    let r;
    {
        let text = String::from("rust");
        r = &text;
    }
    println!("{r}");
}
```

```text
error[E0597]: `text` does not live long enough
 --> dangling.rs:5:13
  |
4 |         let text = String::from("rust");
  |             ---- binding `text` declared here
5 |         r = &text;
  |             ^^^^^ borrowed value does not live long enough
6 |     }
  |     - `text` dropped here while still borrowed
7 |     println!("{r}");
  |                - borrow later used here
```

The same happens to a function that tries to return a reference to its own local variable. In that case, return the value itself, by move. Stage 10 covers references that go in and come out of functions.

## Taking what is only borrowed

```rust
fn main() {
    let names = vec![String::from("Ana")];
    let first = names[0];
    println!("{first}");
}
```

```text
error[E0507]: cannot move out of index of `Vec<String>`
 --> move_out.rs:3:17
  |
3 |     let first = names[0];
  |                 ^^^^^^^^ move occurs because value has type `String`, which does not implement the `Copy` trait
```

Moving the item would leave a hole in the `Vec`. Borrow with `&names[0]`, or use a method that takes the item out and closes the gap, such as `names.remove(0)`.

```bash
cargo run -p s05-borrowing --example 03_borrow_checker
```

Next: [Slices](04-slices.md)
