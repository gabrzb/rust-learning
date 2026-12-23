# 4. Ownership

Every program that asks the heap for memory has to give it back at some point. In C, the programmer calls `free`: forget it and memory leaks, call it twice and memory can get corrupted. In Java and Go, a garbage collector looks for what is no longer in use, and that search costs time while the program runs.

Rust settles the question at compile time, with three rules:

1. Every value has an owner.
2. There is only one owner at a time.
3. When the owner goes out of scope, the value is dropped.

The owner is usually a variable, but it can also be a struct field or a slot in a `Vec`. Code that breaks one of the rules doesn't compile.

## Notes

1. [Move](01-move.md): what happens in `let s2 = s1`
2. [Clone and Copy](02-clone-and-copy.md): when there really are two values
3. [Drop](03-drop.md): the moment memory is given back
4. [Functions](04-functions.md): ownership when passing and returning values

## Predict first

Decide whether each snippet compiles and what it prints. Then check on your machine and in the [solutions](../../solutions/04-ownership/README.md).

**A**

```rust
let a = String::from("x");
let list = vec![a];
println!("{a} {}", list.len());
```

**B**

```rust
let mut a = [1, 2, 3];
let b = a;
a[0] = 2;
println!("{} {}", b[0], a[0]);
```

**C**, using the `Notice` type from the [Drop](03-drop.md) note

```rust
let _ = Notice("x");
let _y = Notice("y");
println!("end");
```

## Exercises

There are five functions in [src/lib.rs](src/lib.rs). Some tests compare memory addresses to find out whether the text was moved or copied, so a correct answer with one `clone` too many also fails.

```bash
cargo test -p s04-ownership
cargo test -p s04-ownership ex1   # only the first one
```

## Further reading

- [The Book: What Is Ownership?](https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html)
- [Rust by Example: Ownership and moves](https://doc.rust-lang.org/rust-by-example/scope/move.html)
- [std::ops::Drop](https://doc.rust-lang.org/std/ops/trait.Drop.html)
