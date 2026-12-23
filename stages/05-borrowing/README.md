# 5. Borrowing

Stage 4 ended with a nuisance: to let a function read a `String`, you had to give it away and ask for it back. A **reference** solves this. It gives access to a value without taking ownership, and creating one is called **borrowing**.

The compiler keeps two promises about references: they never point to something that is gone, and nobody changes a value while someone else is reading it. The part of the compiler that checks this is the **borrow checker**.

## Notes

1. [Shared references](01-shared-references.md): reading without owning
2. [Mutable references](02-mutable-references.md): changing what belongs to someone else
3. [The borrow checker](03-the-borrow-checker.md): the errors you will meet and how to get past them
4. [Slices](04-slices.md): borrowing only a part

## Predict first

Decide whether each snippet compiles and what it prints. The answers are in the [solutions](../../solutions/05-borrowing/README.md).

**A**

```rust
let mut n = 1;
let r = &mut n;
*r += 1;
n += 1;
println!("{n}");
```

**B**

```rust
let mut n = 1;
let r = &mut n;
n += 1;
*r += 1;
println!("{n}");
```

**C**

```rust
let text = String::from("borrow");
let part = &text[1..4];
drop(text);
println!("{part}");
```

## Exercises

There are six functions in [src/lib.rs](src/lib.rs). None of them needs `clone`.

```bash
cargo test -p s05-borrowing
```

## Further reading

- [The Book: References and Borrowing](https://doc.rust-lang.org/book/ch04-02-references-and-borrowing.html)
- [The Book: The Slice Type](https://doc.rust-lang.org/book/ch04-03-slices.html)
- [Rust by Example: Borrowing](https://doc.rust-lang.org/rust-by-example/scope/borrow.html)

After this stage, you can build the first project: the [guessing game](../../projects/01-guessing-game/README.md).
