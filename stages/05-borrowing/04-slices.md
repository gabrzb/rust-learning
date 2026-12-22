# Slices

A slice is a reference to a stretch of consecutive items. It holds the address of the first one and how many there are:

```rust
let text = String::from("hello world");
let hello = &text[0..5];
let world = &text[6..];
println!("{hello}, {world}"); // hello, world
```

![A slice stores a pointer into the String's text and a length](diagrams/slice-over-string.excalidraw.svg)

No text is copied. Ranges follow the same rules as in the `for`: `..5` starts at the beginning, `6..` goes to the end, and `..` takes everything.

There are two families:

| Slice | Part of | Where the data is |
|---|---|---|
| `&str` | text | in a `String`, in a literal, anywhere |
| `&[T]` | list | in a `Vec<T>`, in an array, anywhere |

The literal of stage 3 was already a slice: `"rust"` is a `&str` pointing into the executable.

## Prefer slices in parameters

A function that takes `&String` only accepts a `String`. With `&str`, it accepts any text:

```rust
fn first_letter_is_upper(text: &str) -> bool {
    text.starts_with(char::is_uppercase)
}

let name = String::from("Ana");
println!("{}", first_letter_is_upper(&name));     // String
println!("{}", first_letter_is_upper("bia"));     // literal
println!("{}", first_letter_is_upper(&name[1..])); // part
```

Rust turns a `&String` into a `&str` on its own. The same goes for `&Vec<T>` and `&[T]`, and Clippy warns when you use the longer form.

To change items without changing the length, the parameter is `&mut [T]`. To add or remove items, only `&mut Vec<T>` will do.

## A slice is a borrow

It follows the same rules as any reference. That is what avoids the old bug of an index that no longer matches its text:

```rust
let mut text = String::from("hello world");
let word = &text[..5];
text.clear(); // E0502: `word` is still in use
println!("{word}");
```

## Bounds

An index past the end causes a panic. In text there is one more requirement: the cut must fall between two characters. `&"café"[..4]` panics because `é` takes bytes 3 and 4. When the position comes from outside, use `get`, which returns an `Option` instead of panicking.

```bash
cargo run -p s05-borrowing --example 04_slices
```

Now, the [exercises](README.md#exercises).
