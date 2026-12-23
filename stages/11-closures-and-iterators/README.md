# 11. Closures and iterators

In the previous stages, you went through lists with `for` and a mutable variable outside. Much of the Rust code you will read does it another way:

```rust
let scores = [72, 95, 88, 40];
let best: Vec<i32> = scores.iter().filter(|s| **s >= 70).map(|s| s + 5).collect();
println!("{best:?}"); // [77, 100, 93]
```

The pieces between `|...|` are **closures**, functions without a name that can see the variables around them. The rest is an **iterator** chain. This stage covers both.

## Notes

1. [Closures](01-closures.md): capturing what is around
2. [Fn, FnMut and FnOnce](02-fn-traits.md): receiving and returning closures
3. [Iterators](03-iterators.md): one item at a time, on demand
4. [Adapters and consumers](04-adapters-and-consumers.md): the methods you will use most

## Predict first

Decide whether each snippet compiles and what it prints. The answers are in the [solutions](../../solutions/11-closures-and-iterators/README.md).

**A**

```rust
let numbers = [1, 2, 3];
numbers.iter().map(|n| println!("{n}"));
println!("end");
```

**B**

```rust
let mut total = 0;
let mut add = |n| total += n;
add(2);
add(3);
println!("{total}");
```

**C**

```rust
let found = (1..)
    .inspect(|n| print!("{n} "))
    .filter(|n| n % 3 == 0)
    .nth(1);
println!("-> {found:?}");
```

## Exercises

There are seven exercises in [src/lib.rs](src/lib.rs). Solve numbers 3 to 6 without `for` and without `mut`.

```bash
cargo test -p s11-closures-and-iterators
```

## Further reading

- [The Book: Iterators and Closures](https://doc.rust-lang.org/book/ch13-00-functional-features.html)
- [std::iter::Iterator](https://doc.rust-lang.org/std/iter/trait.Iterator.html)

After this stage, build the third project: the [mini grep](../../projects/03-mini-grep/README.md).
