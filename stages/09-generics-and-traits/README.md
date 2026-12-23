# 9. Generics and traits

You have been using both since the start. `Vec<T>`, `Option<T>` and `Result<T, E>` are generic, and `Debug`, `Clone`, `Drop` and `From` are traits. Now you will write your own.

A **generic** lets the same code work with many types. A **trait** says what a type has to know how to do. They complete each other: "this function accepts any type, as long as it can be compared".

## Notes

1. [Generics](01-generics.md): one function, many types
2. [Traits](02-traits.md): behavior in common
3. [Traits of the standard library](03-standard-traits.md): fitting in with the rest of Rust
4. [impl and dyn](04-impl-and-dyn.md): deciding the type at compile time or while running

## Predict first

Decide whether each snippet compiles and what it prints. The answers are in the [solutions](../../solutions/09-generics-and-traits/README.md).

**A**

```rust
struct Pair<T> {
    a: T,
    b: T,
}

let p = Pair { a: 1, b: 2.5 };
println!("{}", p.b);
```

**B**

```rust
trait Greet {
    fn name(&self) -> String;
    fn greet(&self) -> String {
        format!("Hi, {}", self.name())
    }
}

struct Cat;

impl Greet for Cat {
    fn name(&self) -> String {
        String::from("Tom")
    }
}

println!("{}", Cat.greet());
```

**C**

```rust
use std::fmt::Display;

let items: Vec<Box<dyn Display>> = vec![Box::new(1), Box::new("two"), Box::new(3.5)];
for item in &items {
    print!("{item} ");
}
```

## Exercises

[src/lib.rs](src/lib.rs) has six exercises. In two of them, part of the job is to complete the signature.

```bash
cargo test -p s09-generics-and-traits
```

## Further reading

- [The Book: Generic Types, Traits, and Lifetimes](https://doc.rust-lang.org/book/ch10-00-generics.html)
- [Rust by Example: Traits](https://doc.rust-lang.org/rust-by-example/trait.html)
