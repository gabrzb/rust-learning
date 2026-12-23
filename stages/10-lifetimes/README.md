# 10. Lifetimes

Every reference has a **lifetime**: the stretch of code in which it can be used. The borrow checker has been working them out for you since stage 5. Sometimes it lacks information, usually in the signature of a function or in a struct, and then you have to write it.

The syntax scares people more than the idea does. An annotation such as `'a` doesn't make anything live longer. It only describes a relationship: "this result points into that parameter".

## Notes

1. [The owner comes first](01-the-owner-comes-first.md): what the compiler compares
2. [Annotations in functions](02-annotations-in-functions.md): telling where the result comes from
3. [Elision](03-elision.md): why you rarely write them
4. [Structs and 'static](04-structs-and-static.md): storing references

## Fix the signatures

These three pieces of code don't compile. Change only the signatures, or the definition of the struct, and test them in a project of your own. The answers are in the [solutions](../../solutions/10-lifetimes/README.md).

**A**

```rust
fn first_or(items: &[String], default: &String) -> &String {
    items.first().unwrap_or(default)
}
```

**B.** The function alone is accepted, but `main` can't use it like this. What does the result really depend on?

```rust
fn trim_prefix<'a>(text: &'a str, prefix: &'a str) -> &'a str {
    text.strip_prefix(prefix).unwrap_or(text)
}

fn main() {
    let line = String::from("> hello");
    let result;
    {
        let prefix = String::from("> ");
        result = trim_prefix(&line, &prefix);
    }
    println!("{result}");
}
```

**C**

```rust
struct Quote {
    text: &str,
    author: &str,
}
```

## Exercises

[src/lib.rs](src/lib.rs) has five exercises. The annotations are ready, and it is worth understanding each one before solving. None of them needs a new `String`.

```bash
cargo test -p s10-lifetimes
```

## Further reading

- [The Book: Validating References with Lifetimes](https://doc.rust-lang.org/book/ch10-03-lifetime-syntax.html)
- [Rust by Example: Lifetimes](https://doc.rust-lang.org/rust-by-example/scope/lifetime.html)
