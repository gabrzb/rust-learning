# 7. Collections and modules

Two subjects that go together once a program grows: where to keep many values, and how to split the code into parts that don't depend on each other's details.

## Notes

1. [Vec](01-vec.md): the everyday list
2. [Text and UTF-8](02-text-and-utf8.md): why `text[0]` doesn't exist
3. [HashMap](03-hashmap.md): finding by key
4. [Modules](04-modules.md): files, visibility and crates

## Predict first

Decide whether each snippet compiles and what it prints. The answers are in the [solutions](../../solutions/07-collections-and-modules/README.md).

**A**

```rust
let list = vec![1, 2, 3];
println!("{:?} {:?}", list.get(3), list.first());
println!("{}", list[3]);
```

**B**

```rust
let word = "naïve";
println!("{} {}", word.len(), word.chars().count());
```

**C**

```rust
use std::collections::HashMap;

let mut stock = HashMap::new();
stock.insert("apple", 3);
stock.insert("apple", 5);
*stock.entry("pear").or_insert(0) += 1;
println!("{:?} {:?} {}", stock.get("apple"), stock.get("pear"), stock.len());
```

## Exercises

There are five functions in [src/lib.rs](src/lib.rs) and a module in [src/inventory.rs](src/inventory.rs).

```bash
cargo test -p s07-collections-and-modules
```

## Further reading

- [The Book: Common Collections](https://doc.rust-lang.org/book/ch08-00-common-collections.html)
- [The Book: Packages, Crates, and Modules](https://doc.rust-lang.org/book/ch07-00-managing-growing-projects-with-packages-crates-and-modules.html)
- [std::collections](https://doc.rust-lang.org/std/collections/index.html)
