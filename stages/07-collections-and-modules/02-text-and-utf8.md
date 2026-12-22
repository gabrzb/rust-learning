# Text and UTF-8

```rust
fn main() {
    let word = String::from("café");
    let c = word[3];
}
```

```text
error[E0277]: the type `str` cannot be indexed by `{integer}`
 --> index_string.rs:3:18
  |
3 |     let c = word[3];
  |                  ^ string indices are ranges of `usize`
```

The question "what is at position 3?" has more than one answer. In UTF-8, each character takes from 1 to 4 bytes:

![The word café has 4 characters and 5 bytes](diagrams/utf8.excalidraw.svg)

Position 3 could be the fourth character or the fourth byte, which is only half of the `é`. Rust makes you say which one you want:

```rust
let word = "café";
println!("{:?}", word.chars().nth(3)); // Some('é')
println!("{}", word.as_bytes()[3]);    // 195
```

`chars().nth(3)` goes through the text from the start, because there is no way to know where the fourth character begins. That is another reason not to hide it behind `[]`, which looks instant.

## Cutting safely

`char_indices` gives each character with the byte where it starts, which is what a slice needs:

```rust
let word = "café";
for (position, c) in word.char_indices() {
    print!("{position}:{c} "); // 0:c 1:a 2:f 3:é
}
```

`find` also returns byte positions, so `&text[..i]` with an `i` that came from `find` never panics.

## What a character is

A `char` is a Unicode code point, which isn't always what a person sees as one letter. The `é` can also be written as an `e` followed by an accent, and many emojis combine several code points:

```rust
let composed = "\u{e9}";
let combined = "e\u{301}";
println!("{composed} {combined} {}", composed == combined); // é é false
```

If you need to count what the reader sees, look for the `unicode-segmentation` crate.

## Everyday operations

```rust
let line = "  milk, bread ,eggs ";

for item in line.split(',') {
    print!("[{}] ", item.trim()); // [milk] [bread] [eggs]
}

println!("{}", line.trim().replace(',', ";").to_uppercase());
println!("{}", ["a", "b"].join("-")); // a-b
```

`split` and `trim` return slices of the original text and copy nothing. `replace` and `to_uppercase` create a new `String`.

To build text piece by piece, use `push_str` or `format!`. With `a + &b`, `a` is moved and reused.

```bash
cargo run -p s07-collections-and-modules --example 02_text
```

Next: [HashMap](03-hashmap.md)
