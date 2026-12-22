# Traits

A trait lists methods that a type promises to have. It resembles an interface, with a few differences that appear along the way.

```rust
trait Summary {
    fn title(&self) -> String;

    fn summary(&self) -> String {
        format!("{}...", self.title())
    }
}

struct Article { headline: String }
struct Message { from: String, text: String }

impl Summary for Article {
    fn title(&self) -> String {
        self.headline.clone()
    }
}

impl Summary for Message {
    fn title(&self) -> String {
        format!("Message from {}", self.from)
    }

    fn summary(&self) -> String {
        format!("{}: {}", self.from, self.text)
    }
}

let article = Article { headline: String::from("Rust 1.0") };
let message = Message { from: String::from("Ana"), text: String::from("hi") };
println!("{}", article.summary()); // Rust 1.0...
println!("{}", message.summary()); // Ana: hi
```

`title` is mandatory. `summary` has a **default implementation**, which `Article` accepts and `Message` replaces.

Each implementation is in its own block, apart from the definition of the type. That is why you can add a trait to a type that already exists, even one from the standard library:

```rust
trait Shout {
    fn shout(&self) -> String;
}

impl Shout for str {
    fn shout(&self) -> String {
        format!("{}!", self.to_uppercase())
    }
}

println!("{}", "hey".shout()); // HEY!
```

To call a method that comes from a trait, the trait must be in scope. If a method "doesn't exist" and the documentation says it does, a `use` is probably missing.

## The orphan rule

Either the trait or the type has to be yours. You can't implement a trait from someone else for a type from someone else:

```text
error[E0117]: only traits defined in the current crate can be implemented for types defined outside of the crate
 --> orphan.rs:1:1
  |
1 | impl std::fmt::Display for Vec<i32> {
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^--------
  |                            |
  |                            `Vec` is not defined in the current crate
```

Otherwise, two libraries could implement the same thing in different ways and there would be no way to choose. The usual way out is the [newtype](../06-modeling-data/01-structs-and-methods.md#tuple-structs): wrap the `Vec` in a struct of your own.

## Requiring traits

A generic function asks for what it needs. With more than one bound, use `+`. When the line gets long, move them to a `where`:

```rust
use std::fmt::{Debug, Display};

fn show<T: Display>(item: T) {
    println!("{item}");
}

fn compare<A, B>(a: A, b: B) -> String
where
    A: Display + PartialEq<B>,
    B: Debug,
{
    if a == b { format!("{a} matches") } else { format!("{a} is not {b:?}") }
}

show(10);
println!("{}", compare(String::from("x"), "y")); // x is not "y"
```

Ask for the minimum. Each extra bound excludes types that could use your function.

```bash
cargo run -p s09-generics-and-traits --example 02_traits
```

Next: [Traits of the standard library](03-standard-traits.md)
