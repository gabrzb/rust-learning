# Clone and Copy

Sometimes you do want two independent values. Rust has two ways to get there, and they differ in who asks for the copy.

![Copy duplicates the value on the stack; clone creates another area on the heap](diagrams/copy-and-clone.excalidraw.svg)

## Clone: you ask for it

```rust
let a = String::from("rust");
let mut b = a.clone();
b.push_str("acean");
println!("{a} / {b}"); // rust / rustacean
```

`clone` reserves another area on the heap and copies the text there. The longer the text, the more it costs. That's why the call is explicit: anyone reading the code can see the price.

## Copy: it just happens

```rust
let x = 5;
let mut y = x;
y += 1;
println!("{x} / {y}"); // 5 / 6
```

An `i32` takes 4 bytes on the stack and points to nothing on the heap. Copying the bytes already gives you a complete value, so there is no reason to invalidate `x`. Types like this implement `Copy`, and assigning them copies instead of moving.

These are `Copy`:

- integers, `f32` and `f64`, `bool` and `char`;
- tuples and arrays whose items are all `Copy`, such as `(i32, bool)` and `[u8; 4]`;
- shared references (`&T`), which you will meet in stage 5.

`String` and `Vec` are not, because duplicating only the stack fields would create two owners for the same area of the heap.

## In your own types

A struct moves by default, even if it only holds numbers. To make it copy, you have to say so:

```rust
#[derive(Clone, Copy, Debug)]
struct Point {
    x: i32,
    y: i32,
}
```

`Copy` requires `Clone`, which is why they appear together. `Debug` just lets you print with `{:?}`.

One field that isn't `Copy` is enough for the compiler to refuse:

```rust
#[derive(Clone, Copy)]
struct User {
    name: String,
}
```

```text
error[E0204]: the trait `Copy` cannot be implemented for this type
 --> copy.rs:2:8
  |
1 | #[derive(Clone, Copy)]
  |                 ---- in this derive macro expansion
2 | struct User {
  |        ^^^^
3 |     name: String,
  |     ------------ this field does not implement `Copy`
```

The way out here is to derive only `Clone`.

```bash
cargo run -p s04-ownership --example 02_clone_copy
```

Next: [Drop](03-drop.md)
