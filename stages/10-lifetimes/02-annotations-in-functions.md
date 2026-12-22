# Annotations in functions

```rust
fn longest(a: &str, b: &str) -> &str {
    if b.len() > a.len() { b } else { a }
}
```

```text
error[E0106]: missing lifetime specifier
 --> no_lifetime.rs:1:33
  |
1 | fn longest(a: &str, b: &str) -> &str {
  |               ----     ----     ^ expected named lifetime parameter
```

The body is right. The problem is for whoever calls it: does the result point into `a` or into `b`? The compiler checks calls by looking only at the signature, and this one doesn't say.

```rust
fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    if b.len() > a.len() { b } else { a }
}

println!("{}", longest("rust", "go")); // rust
```

`<'a>` declares a name, just like `<T>` declares a type. Reading it aloud: "there is a stretch `'a` in which `a` and `b` are both valid, and the result is valid in that same stretch". In practice, the result lasts as long as the one that **ends first**.

That is why this doesn't compile, even though the winner is `first`:

```rust
fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    if b.len() > a.len() { b } else { a }
}

fn main() {
    let first = String::from("a long text");
    let winner;
    {
        let second = String::from("short");
        winner = longest(&first, &second);
    }
    println!("{winner}");
}
```

```text
error[E0597]: `second` does not live long enough
  --> short_lived.rs:10:34
   |
 9 |         let second = String::from("short");
   |             ------ binding `second` declared here
10 |         winner = longest(&first, &second);
   |                                  ^^^^^^^ borrowed value does not live long enough
11 |     }
   |     - `second` dropped here while still borrowed
12 |     println!("{winner}");
   |                ------ borrow later used here
```

Who wins is only known while running. The signature admits both, so the compiler has to assume the worst.

## Annotate only what is related

If the result always comes from the same parameter, the others stay out:

```rust
fn after<'a>(text: &'a str, marker: &str) -> &'a str {
    match text.find(marker) {
        Some(i) => &text[i + marker.len()..],
        None => "",
    }
}

let line = String::from("name: Ana");
let value;
{
    let marker = String::from(": ");
    value = after(&line, &marker);
} // `marker` is gone, and `value` is still valid
println!("{value}"); // Ana
```

Putting `'a` on `marker` as well would compile, but it would forbid this use for no reason.

When the compiler asks for an annotation, don't scatter `'a` everywhere until it is satisfied. Ask which parameter the result comes from, and write that.

```bash
cargo run -p s10-lifetimes --example 02_annotations
```

Next: [Elision](03-elision.md)
