# 6. Modeling data

A struct says that a value has this **and** that. An enum says that it is this **or** that. With both you can describe data so that impossible situations can't even be written, and `match` makes sure no case is left out.

There are no classes or inheritance in Rust. Data goes in structs and enums, and behavior goes in `impl` blocks.

## Notes

1. [Structs and methods](01-structs-and-methods.md): grouping fields and giving them behavior
2. [Enums](02-enums.md): a value that takes one of several forms
3. [match](03-match.md): one answer for each form
4. [Option](04-option.md): when there may be no value

## Predict first

Decide whether each snippet compiles and what it prints. The answers are in the [solutions](../../solutions/06-modeling-data/README.md).

**A**

```rust
struct User {
    name: String,
    age: u8,
}

let ana = User { name: String::from("Ana"), age: 30 };
let bia = User { name: String::from("Bia"), ..ana };
println!("{} {}", ana.name, bia.age);
```

**B**

```rust
let n = 7;
let kind = match n {
    0..=9 => "one digit",
    7 => "seven",
    _ => "other",
};
println!("{kind}");
```

**C**

```rust
let name = Some(String::from("Ana"));
if let Some(n) = name {
    println!("{n}");
}
println!("{name:?}");
```

## Exercises

[src/lib.rs](src/lib.rs) has six exercises. The last one prepares a piece of the next project.

```bash
cargo test -p s06-modeling-data
```

## Further reading

- [The Book: Structs](https://doc.rust-lang.org/book/ch05-00-structs.html)
- [The Book: Enums and Pattern Matching](https://doc.rust-lang.org/book/ch06-00-enums.html)
- [std::option](https://doc.rust-lang.org/std/option/index.html)
