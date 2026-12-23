# 3. Memory

In many languages you can work for years without thinking about where a value is stored. In Rust, the difference between stack and heap explains why some assignments copy and others move, and why the compiler cares about who frees what. This stage builds the mental picture that ownership depends on.

## Notes

1. [Stack and heap](01-stack-and-heap.md): two places, two costs
2. [Inside a String](02-inside-a-string.md): pointer, length and capacity
3. [When memory is freed](03-when-memory-is-freed.md): the problem ownership solves

## Predict first

Decide what each snippet prints. The answers are in the [solutions](../../solutions/03-memory/README.md).

**A**

```rust
let short = String::from("a");
let long = "a".repeat(1000);
println!("{} {}", size_of_val(&short), size_of_val(&long));
```

**B**

```rust
let mut text = String::with_capacity(10);
text.push_str("rust");
println!("{} {}", text.len(), text.capacity());
```

**C**

```rust
let mut text = String::from("rust");
text.clear();
println!("{} {}", text.len(), text.capacity());
```

## Exercises

There are four functions in [src/lib.rs](src/lib.rs). You will need `with_capacity`, `len`, `capacity`, `push` and `shrink_to_fit`, all described in the [`String` documentation](https://doc.rust-lang.org/std/string/struct.String.html).

```bash
cargo test -p s03-memory
```

## Further reading

- [The Book: What Is Ownership?](https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html)
- [std::string::String](https://doc.rust-lang.org/std/string/struct.String.html)
