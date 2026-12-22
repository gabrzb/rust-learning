# Inside a String

![A String has three fields on the stack that describe an area on the heap; a literal points into the program itself](diagrams/string-in-memory.excalidraw.svg)

- **ptr**: the address of the text on the heap.
- **len**: how many bytes are in use.
- **cap**: how many bytes were reserved.

Each field takes 8 bytes on a 64-bit machine, so every `String` takes 24 bytes on the stack, whether it is empty or holds an entire book.

## Growing

As long as `len` is below `cap`, adding text only writes into the reserved area. When space runs out, the `String` asks for a larger area, moves the content there and frees the old one:

```rust
let mut text = String::new();
let mut last = text.capacity();

for _ in 0..40 {
    text.push('x');
    if text.capacity() != last {
        last = text.capacity();
        println!("len {:2} -> capacity {last}", text.len());
    }
}
```

```text
len  1 -> capacity 8
len  9 -> capacity 16
len 17 -> capacity 32
len 33 -> capacity 64
```

The capacity doubles each time, so moves become rarer as the text grows. The exact numbers are a choice of the standard library and may change.

An empty `String` reserves nothing. If you already know the final size, reserve it at once and avoid the moves along the way:

```rust
let mut text = String::with_capacity(40);
```

## Length is in bytes

```rust
println!("{}", "coffee".len()); // 6
println!("{}", "café".len());   // 5
```

Text is stored as UTF-8, and `é` takes two bytes. Stage 7 covers what this means for indexes and slices.

## Literals

A text written in the code, such as `"rust"`, is stored inside the executable. The variable only holds the address and the length, with type `&str`. There is no capacity because that text can't grow.

`String::from("rust")` reserves an area on the heap and copies those bytes there. From then on, you have a text that can change.

```bash
cargo run -p s03-memory --example 02_string
```

Next: [When memory is freed](03-when-memory-is-freed.md)
