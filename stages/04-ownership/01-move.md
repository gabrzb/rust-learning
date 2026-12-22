# Move

A `String` has two parts. Three fields sit on the stack: the pointer, the length (`len`) and the capacity (`cap`). The text itself lives on the heap, at the address the pointer holds.

```rust
let s1 = String::from("rust");
let s2 = s1;
```

The second line copies the three fields and leaves the text where it is. If both variables stayed valid, both would try to free the same address at the end of the scope. To prevent that, the compiler treats `s1` as invalid and `s2` becomes the owner. This transfer is called a **move**.

![Before and after the move: s1 becomes invalid and s2 points to the same text on the heap](diagrams/move.excalidraw.svg)

It costs as much as copying three fields, whether the text has 4 bytes or 4 megabytes.

## The error you will see

```rust
fn main() {
    let s1 = String::from("rust");
    let s2 = s1;

    println!("{s1} {s2}");
}
```

```text
error[E0382]: borrow of moved value: `s1`
 --> move.rs:5:16
  |
2 |     let s1 = String::from("rust");
  |         -- move occurs because `s1` has type `String`, which does not implement the `Copy` trait
3 |     let s2 = s1;
  |              -- value moved here
4 |
5 |     println!("{s1} {s2}");
  |                ^^ value borrowed here after move
```

The message tells the story in order: where the variable was created, where the value left it, and where you tried to use it afterwards. The compiler also suggests a `clone()`. That fixes the error, but first ask whether you really need two copies of the text.

## Where else it happens

Anything that receives the value becomes the new owner:

```rust
let name = String::from("Ana");
let mut names = Vec::new();
names.push(name); // now the Vec is the owner
```

The `for` loop catches many people, because the move isn't written anywhere:

```rust
let names = vec![String::from("Ana"), String::from("Bia")];

for name in names {
    println!("{name}");
}

println!("{}", names.len()); // E0382
```

The loop takes the `Vec` and hands out one item per iteration. To go through it without consuming it, write `for name in &names`, which borrows the `Vec`. Borrowing is the subject of stage 5.

## The variable can come back

A move invalidates the variable's value, not its name. If it is `mut`, it accepts another one:

```rust
let mut color = String::from("blue");
let old = color;
color = String::from("green");
println!("{old} -> {color}"); // blue -> green
```

To check that the text keeps the same address:

```bash
cargo run -p s04-ownership --example 01_move
```

Next: [Clone and Copy](02-clone-and-copy.md)
